//! Where the data key lives on Android.
//!
//! The key that opens the memory and task files used to sit beside them in a
//! file with owner-only permissions. That stops another app on a normal phone,
//! and it does not stop anyone who can read the app's data directory, or a
//! rooted device.
//!
//! On Android the key is now wrapped by an AES key that the Android Keystore
//! holds and the app can use but never read, and only the wrapped copy is
//! written to disk. If the Keystore cannot be used at all, the app falls back
//! to the key file and says so: a phone that cannot open its own data would be
//! worse than the weakness this closes.
//!
//! This has been compiled for arm64 and never run on a device. AUDIT.md says so
//! in the same words.

/// The alias the Keystore holds the wrapping key under. Changing it means the
/// old wrapped key can no longer be opened, so it is a version, not a label.
pub const ALIAS: &str = "zenvi.data.key.v1";

/// Wraps a data key. The result is what gets written: a 12-byte nonce followed
/// by the sealed key, so the nonce travels with the blob and nothing else has
/// to be stored.
pub fn wrap(plain: &[u8]) -> Result<Vec<u8>, String> {
    platform::wrap(plain)
}

/// Opens a wrapped data key. A blob that does not authenticate is an error, not
/// a new key: a silent replacement would make the saved data unreadable.
pub fn unwrap(blob: &[u8]) -> Result<Vec<u8>, String> {
    platform::unwrap(blob)
}

/// Whether this build has a Keystore path at all. False on desktop, where the
/// key file is the only option.
pub fn available() -> bool {
    platform::AVAILABLE
}

#[cfg(target_os = "android")]
mod platform {
    //! The Android implementation, through the JVM the activity already runs.
    //!
    //! Every call is checked: the Java exceptions are turned into a string that
    //! goes to the log, and the caller falls back rather than guessing.

    use jni::objects::{JObject, JValue};
    use jni::{Env, JavaVM};

    pub const AVAILABLE: bool = true;

    type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

    /// Runs one closure with a JNI environment attached to this thread.
    fn with_env<T>(f: impl FnOnce(&mut Env) -> R<T>) -> Result<T, String> {
        let app = crate::ANDROID_APP
            .get()
            .ok_or_else(|| "the Android app handle is not ready".to_string())?;
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
        vm.attach_current_thread(f)
            .map_err(|e| format!("the Android Keystore could not be reached: {e}"))
    }

    /// Encrypts (`iv` None) or decrypts (`iv` Some) with the Keystore key,
    /// creating that key on first use.
    fn cipher(decrypt_iv: Option<&[u8]>, input: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
        with_env(|env| {
            let ks_class = env.find_class("java/security/KeyStore")?;
            let provider = env.new_string("AndroidKeyStore")?;
            let ks = env
                .call_static_method(
                    ks_class,
                    "getInstance",
                    "(Ljava/lang/String;)Ljava/security/KeyStore;",
                    &[JValue::Object(&provider)],
                )?
                .l()?;
            let nothing = JObject::null();
            env.call_method(
                &ks,
                "load",
                "(Ljava/security/KeyStore$LoadStoreParameter;)V",
                &[JValue::Object(&nothing)],
            )?;
            let alias = env.new_string(super::ALIAS)?;
            let present = env
                .call_method(
                    &ks,
                    "containsAlias",
                    "(Ljava/lang/String;)Z",
                    &[JValue::Object(&alias)],
                )?
                .z()?;
            if !present {
                let aes = env.new_string("AES")?;
                let generator = env
                    .call_static_method(
                        "javax/crypto/KeyGenerator",
                        "getInstance",
                        "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;",
                        &[JValue::Object(&aes), JValue::Object(&provider)],
                    )?
                    .l()?;
                let builder_class =
                    env.find_class("android/security/keystore/KeyGenParameterSpec$Builder")?;
                // PURPOSE_ENCRYPT | PURPOSE_DECRYPT
                let builder = env.new_object(
                    builder_class,
                    "(Ljava/lang/String;I)V",
                    &[JValue::Object(&alias), JValue::Int(3)],
                )?;
                let builder = {
                    let gcm = env.new_string("GCM")?;
                    let modes = env.new_object_array(1, "java/lang/String", JObject::null())?;
                    modes.set_element(env, 0, &gcm)?;
                    env.call_method(
                        &builder,
                        "setBlockModes",
                        "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;",
                        &[JValue::Object(&modes)],
                    )?
                    .l()?
                };
                let builder = {
                    let padding = env.new_string("NoPadding")?;
                    let paddings = env.new_object_array(1, "java/lang/String", JObject::null())?;
                    paddings.set_element(env, 0, &padding)?;
                    env.call_method(
                        &builder,
                        "setEncryptionPaddings",
                        "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;",
                        &[JValue::Object(&paddings)],
                    )?
                    .l()?
                };
                let spec = env
                    .call_method(
                        &builder,
                        "build",
                        "()Landroid/security/keystore/KeyGenParameterSpec;",
                        &[],
                    )?
                    .l()?;
                env.call_method(
                    &generator,
                    "init",
                    "(Ljava/security/spec/AlgorithmParameterSpec;)V",
                    &[JValue::Object(&spec)],
                )?;
                env.call_method(&generator, "generateKey", "()Ljavax/crypto/SecretKey;", &[])?;
            }
            let key = env
                .call_method(
                    &ks,
                    "getKey",
                    "(Ljava/lang/String;[C)Ljava/security/Key;",
                    &[JValue::Object(&alias), JValue::Object(&nothing)],
                )?
                .l()?;
            let mode = env.new_string("AES/GCM/NoPadding")?;
            let cipher = env
                .call_static_method(
                    "javax/crypto/Cipher",
                    "getInstance",
                    "(Ljava/lang/String;)Ljavax/crypto/Cipher;",
                    &[JValue::Object(&mode)],
                )?
                .l()?;
            match decrypt_iv {
                None => {
                    env.call_method(
                        &cipher,
                        "init",
                        "(ILjava/security/Key;)V",
                        &[JValue::Int(1), JValue::Object(&key)],
                    )?;
                }
                Some(iv) => {
                    let iv_array = env.byte_array_from_slice(iv)?;
                    let spec_class = env.find_class("javax/crypto/spec/GCMParameterSpec")?;
                    let spec = env.new_object(
                        spec_class,
                        "(I[B)V",
                        &[JValue::Int(128), JValue::Object(&iv_array)],
                    )?;
                    env.call_method(
                        &cipher,
                        "init",
                        "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V",
                        &[JValue::Int(2), JValue::Object(&key), JValue::Object(&spec)],
                    )?;
                }
            }
            let input_array = env.byte_array_from_slice(input)?;
            let output = env
                .call_method(&cipher, "doFinal", "([B)[B", &[JValue::Object(&input_array)])?
                .l()?;
            let bytes = env.convert_byte_array(&output)?;
            // On the way in the nonce is the cipher's own, read back after it
            // ran; on the way out it is the one that was handed in.
            let nonce = match decrypt_iv {
                Some(iv) => iv.to_vec(),
                None => {
                    let iv = env
                        .call_method(&cipher, "getIV", "()[B", &[])?
                        .l()?;
                    env.convert_byte_array(&iv)?
                }
            };
            Ok((bytes, nonce))
        })
    }

    pub fn wrap(plain: &[u8]) -> Result<Vec<u8>, String> {
        let (sealed, nonce) = cipher(None, plain)?;
        if nonce.len() != 12 {
            return Err(format!("the Keystore returned a {}-byte nonce, not 12", nonce.len()));
        }
        let mut blob = Vec::with_capacity(nonce.len() + sealed.len());
        blob.extend_from_slice(&nonce);
        blob.extend_from_slice(&sealed);
        Ok(blob)
    }

    pub fn unwrap(blob: &[u8]) -> Result<Vec<u8>, String> {
        if blob.len() < 13 {
            return Err("the wrapped key is too short to be one".to_string());
        }
        cipher(Some(&blob[..12]), &blob[12..]).map(|(plain, _)| plain)
    }
}

#[cfg(not(target_os = "android"))]
mod platform {
    pub const AVAILABLE: bool = false;

    pub fn wrap(_plain: &[u8]) -> Result<Vec<u8>, String> {
        Err("the Android Keystore is not on this platform".to_string())
    }

    pub fn unwrap(_blob: &[u8]) -> Result<Vec<u8>, String> {
        Err("the Android Keystore is not on this platform".to_string())
    }
}
