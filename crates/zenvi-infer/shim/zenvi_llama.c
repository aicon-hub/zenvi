// A small C shim over llama.cpp.
//
// Rust calls only the functions below. Everything that depends on llama.cpp's
// struct layouts stays here, in C, compiled against the real headers, so an
// upstream layout change breaks the build instead of corrupting memory at run
// time. This is also why there is no bindgen: libclang is not available.

#include "llama.h"
#include "ggml-backend.h"

#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>

/* On Android the engine ships as its own libraries beside the app, and this
   file loads them at first use instead of the app linking them. A linked
   engine runs llama.cpp's static initialisers at process start, before any of
   our code, so a fault there stops the app opening and leaves nothing behind
   to read. Loaded on demand, the same fault happens inside a call the app has
   already marked, and the app itself still opens.

   The names below are the only engine functions this file uses. They are
   resolved once and then reached through the same names, so the rest of the
   file reads as if the library were linked. */
#ifdef ZENVI_LLAMA_DLOPEN
#include <dlfcn.h>

#define ZENVI_LLAMA_FUNCS(X) \
    X(llama_backend_init) \
    X(llama_backend_free) \
    X(llama_model_default_params) \
    X(llama_model_load_from_file) \
    X(llama_model_get_vocab) \
    X(llama_model_free) \
    X(llama_context_default_params) \
    X(llama_init_from_model) \
    X(llama_free) \
    X(llama_n_ctx) \
    X(llama_tokenize) \
    X(llama_token_to_piece) \
    X(llama_batch_get_one) \
    X(llama_decode) \
    X(llama_sampler_chain_default_params) \
    X(llama_sampler_chain_init) \
    X(llama_sampler_chain_add) \
    X(llama_sampler_init_temp) \
    X(llama_sampler_init_dist) \
    X(llama_sampler_sample) \
    X(llama_sampler_accept) \
    X(llama_sampler_free) \
    X(ggml_backend_load_all) \
    X(ggml_backend_dev_count) \
    X(ggml_backend_dev_get) \
    X(ggml_backend_dev_name)

#define ZENVI_PTR(name) static __typeof__(&name) p_##name;
ZENVI_LLAMA_FUNCS(ZENVI_PTR)
#undef ZENVI_PTR

static void *zenvi_lib = NULL;
static const char *zenvi_lib_error = NULL;

/* Loads the engine libraries and resolves everything above. Returns 0, or -1
   with the reason in zenvi_lib_error. RTLD_NOW means a missing symbol fails
   here, inside a marked call, rather than at some later moment. */
static int zenvi_dlopen_lib(void) {
    if (zenvi_lib != NULL) return 0;
    void *lib = dlopen("libllama.so", RTLD_NOW | RTLD_LOCAL);
    if (lib == NULL) {
        const char *e = dlerror();
        zenvi_lib_error = e == NULL ? "libllama.so could not be loaded" : e;
        return -1;
    }
    int missing = 0;
#define ZENVI_RESOLVE(name) \
    p_##name = (__typeof__(p_##name)) dlsym(lib, #name); \
    if (p_##name == NULL) missing++;
    ZENVI_LLAMA_FUNCS(ZENVI_RESOLVE)
#undef ZENVI_RESOLVE
    if (missing != 0) {
        dlclose(lib);
        zenvi_lib_error = "a function the engine needs is missing from libllama.so";
        return -1;
    }
    zenvi_lib = lib;
    return 0;
}

#define llama_backend_init p_llama_backend_init
#define llama_backend_free p_llama_backend_free
#define llama_model_default_params p_llama_model_default_params
#define llama_model_load_from_file p_llama_model_load_from_file
#define llama_model_get_vocab p_llama_model_get_vocab
#define llama_model_free p_llama_model_free
#define llama_context_default_params p_llama_context_default_params
#define llama_init_from_model p_llama_init_from_model
#define llama_free p_llama_free
#define llama_n_ctx p_llama_n_ctx
#define llama_tokenize p_llama_tokenize
#define llama_token_to_piece p_llama_token_to_piece
#define llama_batch_get_one p_llama_batch_get_one
#define llama_decode p_llama_decode
#define llama_sampler_chain_default_params p_llama_sampler_chain_default_params
#define llama_sampler_chain_init p_llama_sampler_chain_init
#define llama_sampler_chain_add p_llama_sampler_chain_add
#define llama_sampler_init_temp p_llama_sampler_init_temp
#define llama_sampler_init_dist p_llama_sampler_init_dist
#define llama_sampler_sample p_llama_sampler_sample
#define llama_sampler_accept p_llama_sampler_accept
#define llama_sampler_free p_llama_sampler_free
#define ggml_backend_load_all p_ggml_backend_load_all
#define ggml_backend_dev_count p_ggml_backend_dev_count
#define ggml_backend_dev_get p_ggml_backend_dev_get
#define ggml_backend_dev_name p_ggml_backend_dev_name
#endif

typedef struct zenvi_handle {
    struct llama_model   *model;
    struct llama_context *ctx;
    const struct llama_vocab *vocab;
    struct llama_sampler *sampler;
} zenvi_handle;

static void set_err(char *err, int errlen, const char *message) {
    if (err && errlen > 0) {
        snprintf(err, (size_t) errlen, "%s", message);
    }
}

void *zenvi_load(const char *path, uint32_t n_ctx, int32_t n_threads, char *err, int errlen) {
#ifdef ZENVI_LLAMA_DLOPEN
    if (zenvi_dlopen_lib() != 0) {
        set_err(err, errlen, zenvi_lib_error);
        return NULL;
    }
#endif
    llama_backend_init();

    struct llama_model_params mparams = llama_model_default_params();
    struct llama_model *model = llama_model_load_from_file(path, mparams);
    if (model == NULL) {
        set_err(err, errlen, "could not load the model file");
        return NULL;
    }

    struct llama_context_params cparams = llama_context_default_params();
    if (n_ctx > 0) {
        cparams.n_ctx = n_ctx;
    }
    if (n_threads > 0) {
        cparams.n_threads = n_threads;
        cparams.n_threads_batch = n_threads;
    }

    struct llama_context *ctx = llama_init_from_model(model, cparams);
    if (ctx == NULL) {
        llama_model_free(model);
        set_err(err, errlen, "could not create a context");
        return NULL;
    }

    /* The sampler chain is built per call from the temperature and seed the
       caller supplies, so the seed belongs to the app rather than to the
       library. A fixed seed here made every answer identical. */

    zenvi_handle *h = (zenvi_handle *) malloc(sizeof(zenvi_handle));
    if (h == NULL) {
        llama_free(ctx);
        llama_model_free(model);
        set_err(err, errlen, "out of memory");
        return NULL;
    }
    h->model = model;
    h->ctx = ctx;
    h->vocab = llama_model_get_vocab(model);
    h->sampler = NULL; /* sampling chains are built per call */
    return h;
}

void zenvi_free(void *handle) {
    zenvi_handle *h = (zenvi_handle *) handle;
    if (h == NULL) {
        return;
    }
    if (h->sampler) llama_sampler_free(h->sampler);
    if (h->ctx) llama_free(h->ctx);
    if (h->model) llama_model_free(h->model);
    free(h);
    llama_backend_free();
}

// Returns the number of tokens produced, or a negative value with `err` set.
int32_t zenvi_generate(
    void *handle,
    const char *prompt,
    int32_t max_tokens,
    float temperature,
    uint32_t seed,
    int (*emit)(const char *piece, int len, void *user),
    void *user,
    char *err,
    int errlen)
{
    zenvi_handle *h = (zenvi_handle *) handle;
    if (h == NULL) {
        set_err(err, errlen, "no model is loaded");
        return -1;
    }

    int32_t n_prompt = -(int32_t) strlen(prompt) - 8;
    llama_token *tokens = (llama_token *) malloc(sizeof(llama_token) * (size_t) (-n_prompt));
    if (tokens == NULL) {
        set_err(err, errlen, "out of memory");
        return -1;
    }

    int32_t n = llama_tokenize(h->vocab, prompt, (int32_t) strlen(prompt), tokens, -n_prompt, true, false);
    if (n <= 0) {
        free(tokens);
        set_err(err, errlen, "could not tokenise the prompt");
        return -1;
    }

    struct llama_batch batch = llama_batch_get_one(tokens, n);
    if (llama_decode(h->ctx, batch) != 0) {
        free(tokens);
        set_err(err, errlen, "the model failed to process the prompt");
        return -1;
    }

    /* Built here, per call: temperature and seed come from the app. */
    struct llama_sampler_chain_params sparams = llama_sampler_chain_default_params();
    struct llama_sampler *chain = llama_sampler_chain_init(sparams);
    llama_sampler_chain_add(chain, llama_sampler_init_temp(temperature));
    llama_sampler_chain_add(chain, llama_sampler_init_dist(seed));

    char piece[256];
    int32_t produced = 0;
    for (int32_t i = 0; i < max_tokens; i++) {
        llama_token token = llama_sampler_sample(chain, h->ctx, -1);
        llama_sampler_accept(chain, token);

        int32_t written = llama_token_to_piece(h->vocab, token, piece, (int32_t) sizeof(piece), 0, false);
        if (written > 0) {
            if (emit) {
                emit(piece, written, user);
            }
        }
        produced++;

        llama_token next = token;
        batch = llama_batch_get_one(&next, 1);
        if (llama_decode(h->ctx, batch) != 0) {
            break;
        }
    }
    llama_sampler_free(chain);
    free(tokens);
    return produced;
}

/* Starts the engine and registers the CPU backends, and nothing else. This is
   the first half of what zenvi_load does, split out so a build can prove where
   a crash happens without a model file on the device. Returns the number of
   devices registered and writes their names into `names`. */
int32_t zenvi_backend_only(char *names, int nameslen) {
    if (names != NULL && nameslen > 0) names[0] = '\0';
#ifdef ZENVI_LLAMA_DLOPEN
    if (zenvi_dlopen_lib() != 0) {
        if (names != NULL && nameslen > 0) snprintf(names, (size_t) nameslen, "%s", zenvi_lib_error);
        return -1;
    }
#endif
    llama_backend_init();
    ggml_backend_load_all();
    int32_t n = (int32_t) ggml_backend_dev_count();
    if (names != NULL && nameslen > 0) {
        size_t used = 0;
        for (int32_t i = 0; i < n; i++) {
            ggml_backend_dev_t dev = ggml_backend_dev_get((size_t) i);
            const char *nm = dev == NULL ? "?" : ggml_backend_dev_name(dev);
            int w = snprintf(names + used, (size_t) nameslen - used, "%s%s", used ? ", " : "", nm);
            if (w < 0 || (size_t) w >= (size_t) nameslen - used) break;
            used += (size_t) w;
        }
    }
    return n;
}

int32_t zenvi_context_size(void *handle) {
    zenvi_handle *h = (zenvi_handle *) handle;
    if (h == NULL) return 0;
    return (int32_t) llama_n_ctx(h->ctx);
}

/* Bionic has no pthread_atfork, and the NDK link fails without it. llama.cpp
   uses it to reset thread state in a forked child, and this app never forks,
   so registering nothing is honest and harmless. The definition is weak so a
   platform that does have the function keeps its own. */
__attribute__((weak)) int pthread_atfork(void (*prepare)(void), void (*parent)(void), void (*child)(void)) {
    (void)prepare;
    (void)parent;
    (void)child;
    return 0;
}
