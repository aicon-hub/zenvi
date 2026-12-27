/* The JNI entry points. Kept in C so the Rust side has no JNI types in it and
   the UTF-16 handling is visible: GetStringChars and NewString, not the
   modified-UTF-8 pair, which is where a character can be lost. */

#include <jni.h>
#include <stdint.h>
#include <stdlib.h>

extern long zenvi_roundtrip(const uint16_t *units, size_t len, uint16_t *out, size_t cap);

JNIEXPORT jstring JNICALL
Java_app_zenvi_views_MainActivity_roundTrip(JNIEnv *env, jclass cls, jstring in) {
    (void) cls;
    if (in == NULL) {
        return NULL;
    }
    jsize len = (*env)->GetStringLength(env, in);
    if (len <= 0) {
        return (*env)->NewString(env, NULL, 0);
    }
    const jchar *chars = (*env)->GetStringChars(env, in, NULL);
    if (chars == NULL) {
        return NULL;
    }
    long need = zenvi_roundtrip((const uint16_t *) chars, (size_t) len, NULL, 0);
    if (need < 0) {
        need = -need;
    }
    jchar *out = (jchar *) malloc((size_t) need * sizeof(jchar));
    jstring result = NULL;
    if (out != NULL) {
        long written = zenvi_roundtrip((const uint16_t *) chars, (size_t) len, (uint16_t *) out, (size_t) need);
        if (written >= 0) {
            result = (*env)->NewString(env, out, (jsize) written);
        }
        free(out);
    }
    (*env)->ReleaseStringChars(env, in, chars);
    return result;
}
