// A small C shim over llama.cpp.
//
// Rust calls only the functions below. Everything that depends on llama.cpp's
// struct layouts stays here, in C, compiled against the real headers, so an
// upstream layout change breaks the build instead of corrupting memory at run
// time. This is also why there is no bindgen: libclang is not available.

#include "llama.h"

#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>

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
