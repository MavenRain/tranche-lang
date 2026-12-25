#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "sha256.h"

/* The token tool of docs/TOKEN-BASELINE.md (S11, A6; Q-S11-1 (a), Q-S11-2
   (a), Q-S11-4 (a), Q-S11-8 (a), Q-S11-9 (a)), the port of the cairn-lang
   tool of S15. Run it from the repo root. `make tokens` runs the modes
   --outputs, --model, --request and --table, `make check` runs --check and
   --estimate, and test/gate.sh runs --outputs on the fixtures of
   test/tokens/:
   - `build/tokcount --outputs DIR [G...]`: for each G (the 5 programs
     when there is no G) DIR has G.want (the langc eval output), G.py.out
     (the output of the Python program) and G.rc (1 row `PRODUCER RC` for
     each producer run; PRODUCER is langc or python). It prints a FAIL line
     for each producer that failed or printed other bytes, then `token
     outputs: M of N` (N = 1 for each G). A producer that prints the right
     bytes and then fails is refused. The Rust files are fixed text: the
     modes below count them, but no mode reads an output of them.
   - `build/tokcount --model FILE`: FILE is the reply of GET /v1/models. It
     prints the id and the `created_at` of the first model in release order.
   - `build/tokcount --request MODEL [FILE]`: it prints the count_tokens
     request body with 1 user message: the text of FILE, or the 1-byte
     frame message `x` when there is no FILE.
   - `build/tokcount --table DIR`: DIR has the replies, NAME.json for each
     counted file (NAME is the file name without its directory) and
     frame.json for the frame message. It prints the counts table (tokens,
     net tokens = tokens minus the frame tokens, SHA-256), the frame line
     and the ratio lines.
   - `build/tokcount --check DOC`: for each counted file, DOC must have 1
     table row `| FILE | ... | HASH |`, and HASH must be the SHA-256 of the
     file now. It prints a FAIL line for each mismatch, then `token report
     hashes: M of 15`.
   - `build/tokcount --estimate`: it prints the estimate block of the
     report (Q-S11-1 (a)): for each counted file the bytes, the estimate
     ceil(bytes / 4) and the SHA-256, the estimate line and the ratio lines
     over the estimates. An estimate is not a tokenizer count.
   The modes --model and --request print their FAIL lines on stderr,
   because their stdout is data. Each mode exits 0 on success, 1 after a FAIL line and 2 on a
   usage or write error. */

#define FILE_COUNT 15
#define PROGRAM_COUNT 5
#define LANGUAGE_COUNT 3
#define FRAME_TEXT "x"
#define FRAME_NAME "frame"
#define SPACE " \t\r\n"
#define MODEL_CHARS "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789._-"

/* The counted files, LANGUAGE_COUNT for each G in the order tranche-lang,
   Python, Rust. */
static const char *const counted[FILE_COUNT] = {
  "examples/skill/g1-holder.lang", "test/baseline/g1-holder.py", "test/baseline/rust/src/bin/g1.rs",
  "examples/skill/g2-transfer.lang", "test/baseline/g2-transfer.py", "test/baseline/rust/src/bin/g2.rs",
  "examples/skill/g3-distribute.lang", "test/baseline/g3-distribute.py", "test/baseline/rust/src/bin/g3.rs",
  "examples/skill/g4-amend.lang", "test/baseline/g4-amend.py", "test/baseline/rust/src/bin/g4.rs",
  "examples/skill/g5-treasury.lang", "test/baseline/g5-treasury.py", "test/baseline/rust/src/bin/g5.rs",
};

static const char *const language_name[LANGUAGE_COUNT] = {"tranche-lang", "Python", "Rust"};

/* Reads the file PATH into *DATA (with a NUL after the last byte) and *SIZE.
   Returns 0 when the file cannot be read or when there is no memory. */
static int read_all(const char *path, unsigned char **data, size_t *size) {
  FILE *file = fopen(path, "rb");
  unsigned char *buf = NULL;
  size_t len = 0;
  size_t cap = 0;
  int ok = file != NULL;
  while (ok && !feof(file)) {
    if (len == cap) {
      size_t grown_cap = cap == 0 ? 4096 : 2 * cap;
      unsigned char *grown = realloc(buf, grown_cap + 1);
      ok = grown != NULL;
      if (ok) {
        buf = grown;
        cap = grown_cap;
      }
    }
    if (ok) {
      len += fread(buf + len, 1, cap - len, file);
      ok = !ferror(file);
    }
  }
  if (file != NULL) fclose(file);
  if (!ok) {
    free(buf);
    return 0;
  }
  buf[len] = '\0';
  *data = buf;
  *size = len;
  return 1;
}

/* Writes the SHA-256 of the file PATH to HEX as 64 lowercase hex digits.
   Returns 0 when the file cannot be read. */
static int file_hash(const char *path, char hex[65]) {
  unsigned char *data = NULL;
  size_t size = 0;
  if (!read_all(path, &data, &size)) return 0;
  unsigned char digest[32];
  sha256(data, size, digest);
  free(data);
  for (size_t i = 0; i < 32; i++) snprintf(hex + 2 * i, 3, "%02x", digest[i]);
  return 1;
}

/* Returns the start of the value of the JSON key KEY (with its quotes) at
   or after AT, or NULL. */
static const char *value_after(const char *at, const char *key) {
  size_t key_len = strlen(key);
  const char *found;
  while ((found = strstr(at, key)) != NULL) {
    at = found + key_len;
    const char *colon = at + strspn(at, SPACE);
    if (*colon == ':') return colon + 1 + strspn(colon + 1, SPACE);
  }
  return NULL;
}

static int value_ends_at(const char *end) {
  end += strspn(end, SPACE);
  return *end == ',' || *end == '}';
}

/* Returns the string value of the key KEY at or after AT, with its length
   in *LEN, or NULL. The replies have no escapes in these values. */
static const char *string_after(const char *at, const char *key, size_t *len) {
  const char *value = value_after(at, key);
  if (value == NULL || *value != '"') return NULL;
  value++;
  *len = strcspn(value, "\"");
  return value[*len] == '"' ? value : NULL;
}

/* Compares A (AL bytes) with B (BL bytes) as strings. */
static int compare(const char *a, size_t al, const char *b, size_t bl) {
  int order = memcmp(a, b, al < bl ? al : bl);
  return order != 0 ? order : (al > bl) - (al < bl);
}

/* Returns 0 after the flush of stdout, or 2 on a write error. */
static int flush_status(void) {
  return fflush(stdout) == 0 && !ferror(stdout) ? 0 : 2;
}

/* The name of PATH without its directory. */
static const char *file_name(const char *path) {
  const char *slash = strrchr(path, '/');
  return slash == NULL ? path : slash + 1;
}

/* The API lists models in reverse release order. Use that order because
   RFC 3339 timestamps can have different precisions and offsets. */
static int model_mode(const char *path) {
  unsigned char *data = NULL;
  size_t size = 0;
  if (!read_all(path, &data, &size)) {
    fprintf(stderr, "FAIL: tokens: cannot read %s\n", path);
    return 1;
  }
  const char *text = (const char *)data;
  const char *more = value_after(text, "\"has_more\"");
  const char *models = value_after(text, "\"data\"");
  if (models == NULL || *models != '[') models = "";
  size_t id_len = 0;
  size_t stamp_len = 0;
  const char *id = string_after(models, "\"id\"", &id_len);
  const char *stamp = string_after(models, "\"created_at\"", &stamp_len);
  const char *first_id = id;
  size_t first_id_len = id_len;
  const char *first_stamp = stamp;
  size_t first_stamp_len = stamp_len;
  while (id != NULL && stamp != NULL) {
    id = string_after(id + id_len, "\"id\"", &id_len);
    stamp = string_after(stamp + stamp_len, "\"created_at\"", &stamp_len);
  }
  int full_page = more != NULL && strncmp(more, "false", 5) == 0 && value_ends_at(more + 5);
  int ok = id == NULL && stamp == NULL && first_id != NULL && full_page;
  if (ok) printf("%.*s %.*s\n", (int)first_id_len, first_id, (int)first_stamp_len, first_stamp);
  else fprintf(stderr, "FAIL: tokens: %s is not 1 full page of models, each with an id and a created_at\n", path);
  free(data);
  int status = flush_status();
  return ok ? status : 1;
}

/* Prints the byte C in a JSON string. The bytes from 0x80 stay as they are
   (the files are UTF-8). */
static void put_json_byte(unsigned char c) {
  switch (c) {
  case '"':
    fputs("\\\"", stdout);
    break;
  case '\\':
    fputs("\\\\", stdout);
    break;
  case '\n':
    fputs("\\n", stdout);
    break;
  case '\r':
    fputs("\\r", stdout);
    break;
  case '\t':
    fputs("\\t", stdout);
    break;
  default:
    if (c < 0x20) printf("\\u%04x", (unsigned)c);
    else putchar(c);
  }
}

static int request_mode(const char *model, const char *path) {
  if (model[0] == '\0' || model[strspn(model, MODEL_CHARS)] != '\0') {
    fprintf(stderr, "FAIL: tokens: the model id '%s' is empty or has a byte outside [A-Za-z0-9._-]\n", model);
    return 1;
  }
  unsigned char *data = NULL;
  size_t size = 0;
  if (path != NULL && !read_all(path, &data, &size)) {
    fprintf(stderr, "FAIL: tokens: cannot read %s\n", path);
    return 1;
  }
  const unsigned char *text = path != NULL ? data : (const unsigned char *)FRAME_TEXT;
  size_t len = path != NULL ? size : strlen(FRAME_TEXT);
  printf("{\"model\": \"%s\", \"messages\": [{\"role\": \"user\", \"content\": \"", model);
  for (size_t i = 0; i < len; i++) put_json_byte(text[i]);
  printf("\"}]}\n");
  free(data);
  return flush_status();
}

/* Reads N of the reply DIR/NAME.json (`{"input_tokens": N}`) into *TOKENS.
   Prints a FAIL line and returns 0 when the reply has no count. */
static int reply_tokens(const char *dir, const char *name, unsigned long *tokens) {
  char path[1024];
  int n = snprintf(path, sizeof path, "%s/%s.json", dir, name);
  unsigned char *data = NULL;
  size_t size = 0;
  *tokens = 0;
  if (n < 0 || (size_t)n >= sizeof path || !read_all(path, &data, &size)) {
    printf("FAIL: tokens: cannot read the reply %s/%s.json\n", dir, name);
    return 0;
  }
  const char *value = value_after((const char *)data, "\"input_tokens\"");
  char *end = NULL;
  errno = 0;
  if (value != NULL && *value >= '0' && *value <= '9') *tokens = strtoul(value, &end, 10);
  /* Bound the counts so that the sums and rounding in put_ratios fit. */
  int ok = end != NULL && errno != ERANGE && value_ends_at(end) &&
           *tokens <= ULONG_MAX / (201ul * PROGRAM_COUNT);
  free(data);
  if (!ok) printf("FAIL: tokens: the reply %s/%s.json has no input_tokens count\n", dir, name);
  return ok;
}

/* Prints A over B, half up, with 2 decimals. B is not 0. */
static void put_ratio(unsigned long a, unsigned long b) {
  unsigned long hundredths = (200 * a + b) / (2 * b);
  printf("%lu.%02lu\n", hundredths / 100, hundredths % 100);
}

/* Prints the ratio lines over V, 1 value for each counted file: each
   Python and each Rust value over the tranche-lang value of the same G, then
   the sum of each language over the sum of the tranche-lang values. WHAT
   names the values. Each tranche-lang value is not 0. */
static void put_ratios(const char *what, const unsigned long *v) {
  for (size_t g = 0; g < PROGRAM_COUNT; g++) {
    for (size_t k = 1; k < LANGUAGE_COUNT; k++) {
      printf("ratio of the %s (%s over %s): ", what, counted[LANGUAGE_COUNT * g + k], counted[LANGUAGE_COUNT * g]);
      put_ratio(v[LANGUAGE_COUNT * g + k], v[LANGUAGE_COUNT * g]);
    }
  }
  unsigned long total[LANGUAGE_COUNT] = {0, 0, 0};
  for (size_t i = 0; i < FILE_COUNT; i++) total[i % LANGUAGE_COUNT] += v[i];
  for (size_t k = 1; k < LANGUAGE_COUNT; k++) {
    printf("ratio of the %s (the %d %s files over the %d %s files): ", what, PROGRAM_COUNT, language_name[k], PROGRAM_COUNT, language_name[0]);
    put_ratio(total[k], total[0]);
  }
}

static int table_mode(const char *dir) {
  unsigned long frame = 0;
  int fails = reply_tokens(dir, FRAME_NAME, &frame) ? 0 : 1;
  unsigned long tokens[FILE_COUNT];
  unsigned long net[FILE_COUNT];
  char hex[FILE_COUNT][65];
  for (size_t i = 0; i < FILE_COUNT; i++) {
    int ok = reply_tokens(dir, file_name(counted[i]), &tokens[i]);
    if (ok && tokens[i] <= frame) {
      printf("FAIL: tokens: %s has %lu tokens, not more than the frame (%lu)\n", counted[i], tokens[i], frame);
      ok = 0;
    }
    if (ok && !file_hash(counted[i], hex[i])) {
      printf("FAIL: tokens: cannot read %s\n", counted[i]);
      ok = 0;
    }
    net[i] = ok ? tokens[i] - frame : 0;
    fails += ok ? 0 : 1;
  }
  if (fails > 0) return 1;
  printf("| file | tokens | net | sha256 |\n");
  printf("| :--- | ---: | ---: | :--- |\n");
  for (size_t i = 0; i < FILE_COUNT; i++) printf("| %s | %lu | %lu | %s |\n", counted[i], tokens[i], net[i], hex[i]);
  printf("\nframe: the 1-byte message `%s` is %lu tokens; net = tokens - %lu.\n\n", FRAME_TEXT, frame, frame);
  put_ratios("net tokens", net);
  return flush_status();
}

/* The FAIL text of a counted file, or NULL when its row is right. */
static const char *row_fault(int readable, size_t rows, size_t equal) {
  if (!readable) return "cannot read the file";
  if (rows != 1) return "the report does not have exactly 1 table row of the file";
  return equal == 1 ? NULL : "the hash in the report is not the SHA-256 of the file now";
}

static int check_mode(const char *doc) {
  unsigned char *data = NULL;
  size_t size = 0;
  if (!read_all(doc, &data, &size)) {
    printf("FAIL: tokens: cannot read %s\n", doc);
    printf("token report hashes: 0 of %d\n", FILE_COUNT);
    return 1;
  }
  char head[FILE_COUNT][128];
  char tail[FILE_COUNT][80];
  int readable[FILE_COUNT];
  size_t rows[FILE_COUNT] = {0};
  size_t equal[FILE_COUNT] = {0};
  for (size_t i = 0; i < FILE_COUNT; i++) {
    char hex[65];
    readable[i] = file_hash(counted[i], hex);
    snprintf(head[i], sizeof head[i], "| %s |", counted[i]);
    if (readable[i]) snprintf(tail[i], sizeof tail[i], "| %s |", hex);
    else tail[i][0] = '\0';
  }
  const char *line = (const char *)data;
  const char *end = line + size;
  while (line < end) {
    size_t len = strcspn(line, "\n");
    for (size_t i = 0; i < FILE_COUNT; i++) {
      size_t head_len = strlen(head[i]);
      size_t tail_len = strlen(tail[i]);
      if (len >= head_len && strncmp(line, head[i], head_len) == 0) {
        rows[i]++;
        if (readable[i] && len >= head_len + tail_len && strncmp(line + len - tail_len, tail[i], tail_len) == 0) equal[i]++;
      }
    }
    line += len + 1;
  }
  size_t matched = 0;
  for (size_t i = 0; i < FILE_COUNT; i++) {
    const char *fault = row_fault(readable[i], rows[i], equal[i]);
    if (fault != NULL) printf("FAIL: tokens: %s: %s\n", counted[i], fault);
    matched += fault == NULL ? 1 : 0;
  }
  printf("token report hashes: %zu of %d\n", matched, FILE_COUNT);
  free(data);
  int status = flush_status();
  return matched == FILE_COUNT ? status : 1;
}

/* Prints the estimate block of docs/TOKEN-BASELINE.md (Q-S11-1 (a)): the
   bytes, the estimate ceil(bytes / 4) and the SHA-256 of each counted file,
   the estimate line and the ratio lines over the estimates. */
static int estimate_mode(void) {
  unsigned long bytes[FILE_COUNT];
  unsigned long estimate[FILE_COUNT];
  char hex[FILE_COUNT][65];
  int fails = 0;
  for (size_t i = 0; i < FILE_COUNT; i++) {
    unsigned char *data = NULL;
    size_t size = 0;
    int readable = read_all(counted[i], &data, &size) && file_hash(counted[i], hex[i]);
    free(data);
    if (!readable) printf("FAIL: tokens: cannot read %s\n", counted[i]);
    if (readable && size == 0) printf("FAIL: tokens: %s is empty\n", counted[i]);
    int ok = readable && size > 0;
    bytes[i] = ok ? size : 0;
    estimate[i] = (bytes[i] + 3) / 4;
    fails += ok ? 0 : 1;
  }
  if (fails > 0) return 1;
  printf("| file | bytes | estimate | sha256 |\n");
  printf("| :--- | ---: | ---: | :--- |\n");
  for (size_t i = 0; i < FILE_COUNT; i++) printf("| %s | %lu | %lu | %s |\n", counted[i], bytes[i], estimate[i], hex[i]);
  printf("\nestimate: ceil(bytes / 4) of each file; this is not a tokenizer count.\n\n");
  put_ratios("estimates", estimate);
  return flush_status();
}

/* The producers of `make tokens` (Q-S11-2 (a), Q-S11-4 (a), Q-S11-9
   (a)) and their output files in DIR. */
#define PRODUCER_COUNT 2

static const char *const program_name[PROGRAM_COUNT] = {"g1-holder", "g2-transfer", "g3-distribute", "g4-amend", "g5-treasury"};
static const char *const producer_name[PRODUCER_COUNT] = {"langc", "python"};
static const char *const output_suffix[PRODUCER_COUNT] = {".want", ".py.out"};

/* Reads DIR/G SUFFIX into *DATA and *SIZE. Returns 0 when it cannot. */
static int read_output(const char *dir, const char *g, const char *suffix, unsigned char **data, size_t *size) {
  char path[1024];
  int n = snprintf(path, sizeof path, "%s/%s%s", dir, g, suffix);
  return n >= 0 && (size_t)n < sizeof path && read_all(path, data, size);
}

/* Reads the rows `PRODUCER RC` of DIR/G.rc: RUNS[K] counts the rows of the
   producer K and FAILS[K] the rows with an RC that is not 0. Returns 0 when
   the file cannot be read, is empty, does not end with a newline or has
   another row. */
static int read_rc(const char *dir, const char *g, size_t runs[PRODUCER_COUNT], size_t fails[PRODUCER_COUNT]) {
  unsigned char *data = NULL;
  size_t size = 0;
  if (!read_output(dir, g, ".rc", &data, &size)) return 0;
  const char *line = (const char *)data;
  const char *end = line + size;
  int ok = size > 0 && data[size - 1] == '\n' && memchr(data, '\0', size) == NULL;
  while (ok && line < end) {
    size_t len = strcspn(line, "\n");
    size_t name_len = strcspn(line, " \n");
    size_t rc_len = len > name_len ? len - name_len - 1 : 0;
    const char *rc = line + name_len + (rc_len > 0 ? 1 : 0);
    size_t k = 0;
    while (k < PRODUCER_COUNT && compare(line, name_len, producer_name[k], strlen(producer_name[k])) != 0) k++;
    ok = k < PRODUCER_COUNT && rc_len > 0 && strspn(rc, "0123456789") == rc_len;
    if (ok) {
      runs[k]++;
      fails[k] += rc_len == 1 && rc[0] == '0' ? 0 : 1;
    }
    line += len + 1;
  }
  free(data);
  return ok;
}

/* Checks the producer outputs of each G in DIR: the langc rows of G.rc are
   all 0 and G.want is not empty, and the Python program has exactly 1 rc
   row, that row is 0, and its output equals G.want. NAMES has COUNT names
   of G; when COUNT is 0 the names are the 5 programs. */
static int outputs_mode(const char *dir, int count, char **names) {
  size_t total = count > 0 ? (size_t)count : (size_t)PROGRAM_COUNT;
  size_t compared = (PRODUCER_COUNT - 1) * total;
  size_t matched = 0;
  for (size_t i = 0; i < total; i++) {
    const char *g = count > 0 ? names[i] : program_name[i];
    size_t runs[PRODUCER_COUNT] = {0, 0};
    size_t fails[PRODUCER_COUNT] = {0, 0};
    unsigned char *want = NULL;
    size_t want_size = 0;
    int rc_ok = read_rc(dir, g, runs, fails);
    if (!rc_ok) printf("FAIL: tokens: %s: %s/%s.rc cannot be read or has a row that is not `PRODUCER RC`\n", g, dir, g);
    int want_ok = rc_ok && runs[0] > 0 && fails[0] == 0 && read_output(dir, g, output_suffix[0], &want, &want_size) && want_size > 0;
    if (rc_ok && !want_ok) printf("FAIL: tokens: %s: the langc eval failed or its output is empty\n", g);
    for (size_t k = 1; want_ok && k < PRODUCER_COUNT; k++) {
      unsigned char *out = NULL;
      size_t out_size = 0;
      int ok = runs[k] == 1 && fails[k] == 0 && read_output(dir, g, output_suffix[k], &out, &out_size) && out_size == want_size && memcmp(out, want, want_size) == 0;
      free(out);
      if (!ok) printf("FAIL: tokens: %s: the %s run failed or its output is not the langc eval output\n", g, producer_name[k]);
      matched += ok ? 1 : 0;
    }
    free(want);
  }
  printf("token outputs: %zu of %zu\n", matched, compared);
  int status = flush_status();
  return matched == compared ? status : 1;
}

int main(int argc, char **argv) {
  if (argc == 3 && strcmp(argv[1], "--model") == 0) return model_mode(argv[2]);
  if ((argc == 3 || argc == 4) && strcmp(argv[1], "--request") == 0) return request_mode(argv[2], argc == 4 ? argv[3] : NULL);
  if (argc == 3 && strcmp(argv[1], "--table") == 0) return table_mode(argv[2]);
  if (argc == 3 && strcmp(argv[1], "--check") == 0) return check_mode(argv[2]);
  if (argc == 2 && strcmp(argv[1], "--estimate") == 0) return estimate_mode();
  if (argc >= 3 && strcmp(argv[1], "--outputs") == 0) return outputs_mode(argv[2], argc - 3, argv + 3);
  printf("FAIL: tokens: usage: build/tokcount --outputs DIR [G...] | --model FILE | --request MODEL [FILE] | --table DIR | --check DOC | --estimate\n");
  return 2;
}
