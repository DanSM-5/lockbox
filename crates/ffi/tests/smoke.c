/* Exercises the C API end to end: keygen, lock, inspect, list, unlock, errors, cancel.
 * Usage: smoke <work-dir>   (exit code 0 = success) */
#include <stdio.h>
#include <string.h>
#include "lockbox.h"

#define CHECK(cond, ...) do { if (!(cond)) { fprintf(stderr, "FAIL %s:%d: ", __FILE__, __LINE__); \
    fprintf(stderr, __VA_ARGS__); fprintf(stderr, " (last error: %s)\n", lb_last_error()); return 1; } } while (0)

static int calls = 0;
static void on_progress(void *user, uint64_t done, uint64_t total, const char *current) {
    (void)done; (void)total; (void)current;
    calls++;
    if (user) lb_cancel_request((const LbCancel *)user);
}

int main(int argc, char **argv) {
    CHECK(argc == 2, "usage: smoke <dir>");
    char input[1024], output[1024], dest[1024], path[2048];
    snprintf(input, sizeof input, "%s/hello.txt", argv[1]);
    snprintf(output, sizeof output, "%s/hello.tar.zst.age", argv[1]);
    snprintf(dest, sizeof dest, "%s/out", argv[1]);
    FILE *f = fopen(input, "w"); CHECK(f != NULL, "create input"); fputs("hello from C\n", f); fclose(f);

    CHECK(lb_abi_version() == LB_ABI_VERSION, "abi version");
    CHECK(strlen(lb_version()) > 0, "version");

    char *identity = NULL, *recipient = NULL;
    CHECK(lb_keygen(LB_KEY_KIND_POST_QUANTUM, "key pass", &identity, &recipient) == LB_STATUS_OK, "keygen");
    CHECK(strncmp(recipient, "age1pq1", 7) == 0, "pq recipient");
    char *again = NULL;
    CHECK(lb_recipient_of(identity, "key pass", &again) == LB_STATUS_OK && strcmp(again, recipient) == 0, "recipient_of");
    lb_string_free(again);
    CHECK(lb_recipient_of(identity, "wrong", &again) == LB_STATUS_WRONG_PASSPHRASE, "wrong key passphrase");

    const char *inputs[] = { input };
    const char *recipients[] = { recipient };
    LbLockOptions lo = { .struct_size = sizeof lo, .inputs = inputs, .n_inputs = 1, .output = output,
                         .recipients = recipients, .n_recipients = 1, .compression = LB_COMPRESSION_ZSTD,
                         .level = -1 };
    char *created = NULL;
    CHECK(lb_lock(&lo, on_progress, NULL, NULL, &created) == LB_STATUS_OK, "lock");
    CHECK(strcmp(created, output) == 0 && calls > 0, "lock output/progress");
    lb_string_free(created);
    CHECK(lb_lock(&lo, NULL, NULL, NULL, NULL) == LB_STATUS_OUTPUT_EXISTS, "no overwrite");
    lo.compression = 42;
    CHECK(lb_lock(&lo, NULL, NULL, NULL, NULL) == LB_STATUS_INVALID_ARGUMENT, "bad compression");

    char *json = NULL;
    CHECK(lb_inspect(output, &json) == LB_STATUS_OK && strstr(json, "\"needs\":\"identity\""), "inspect");
    lb_string_free(json);
    CHECK(lb_inspect(input, &json) == LB_STATUS_NOT_ENCRYPTED, "inspect plain file");

    const char *ids[] = { identity };
    LbUnlockOptions uo = { .struct_size = sizeof uo, .input = output, .dest_dir = dest, .identities = ids,
                           .n_identities = 1, .identity_passphrase = "key pass", .into_subfolder = true };
    CHECK(lb_list(&uo, NULL, NULL, NULL, &json) == LB_STATUS_OK && strstr(json, "\"path\":\"hello.txt\""), "list");
    lb_string_free(json);

    /* A cancel token set from the progress callback stops the job. */
    LbCancel *cancel = lb_cancel_new();
    CHECK(lb_list(&uo, on_progress, cancel, cancel, &json) == LB_STATUS_CANCELLED, "cancel");
    lb_cancel_free(cancel);

    CHECK(lb_unlock(&uo, NULL, NULL, NULL, &json) == LB_STATUS_OK && strstr(json, "\"files\":1"), "unlock: %s", json ? json : "");
    lb_string_free(json);
    snprintf(path, sizeof path, "%s/hello/hello.txt", dest);
    f = fopen(path, "r"); CHECK(f != NULL, "unlocked file exists");
    char buf[64] = {0}; CHECK(fgets(buf, sizeof buf, f) != NULL, "read"); fclose(f);
    CHECK(strcmp(buf, "hello from C\n") == 0, "contents");

    uo.identity_passphrase = NULL; uo.passphrase = "not a passphrase file";
    CHECK(lb_unlock(&uo, NULL, NULL, NULL, NULL) == LB_STATUS_INVALID_INPUT, "passphrase on key file");

    lb_string_free(identity);
    lb_string_free(recipient);
    puts("ok");
    return 0;
}
