# Builds the tranche-lang kernel port (the intent-lang kernel at 67445ae) on the
# tcc-wasm host with TinyCC. See README.md. TARGET (src/front/lower.c and
# src/wasm.c, on src/ir.h) is the Wasm target (S8), and src/js.c the JS
# writer (S9); the tools leave it out.
TCC ?= tcc
CC ?= cc
CFLAGS = -std=c99 -Wall -Werror -Isrc
CLANG_FLAGS = -std=c99 -Wall -Wextra -Wswitch-enum -Werror -fsyntax-only -Isrc
FRONT = src/front/base.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/ringsig.c src/front/claimcom.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/frost.c src/front/sigma.c src/front/jointr.c src/front/transfer.c src/front/withdraw.c src/front/trwire.c src/front/lexer.c src/front/parser.c src/front/front.c src/front/eval.c src/front/check.c src/front/fmt.c src/sha256.c
TARGET = src/front/lower.c src/wasm.c src/js.c src/wgsl.c
SRC = src/main.c src/front/json.c src/front/jsonin.c src/front/codes.c src/mcp.c $(FRONT) $(TARGET)
FRONT_TOOL = test/fronttool.c $(filter-out src/front/front.c,$(FRONT)) src/front/json.c
BLSAG_TOOL = test/blsagtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/sha256.c
RINGSIG_TOOL = test/ringsigtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/ringsig.c src/sha256.c
CLAIM_TOOL = test/claimtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/claimcom.c src/sha256.c
ELGAMAL_TOOL = test/elgamaltool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/sha256.c
THRESHOLD_TOOL = test/thresholdtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/sha256.c
DKG_TOOL = test/dkgtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/dkg.c src/sha256.c
FROST_TOOL = test/frosttool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/dkg.c src/front/frost.c src/sha256.c
SIGMA_TOOL = test/sigmatool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/sigma.c src/sha256.c
BALLOT_TOOL = test/ballottool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/sigma.c src/sha256.c
TRANSFER_TOOL = test/transfertool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/sigma.c src/front/transfer.c src/sha256.c
WITHDRAW_TOOL = test/withdrawtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/sigma.c src/front/transfer.c src/front/withdraw.c src/sha256.c
JOINTR_TOOL = test/jointrtool.c src/front/u256.c src/front/field.c src/front/secp256k1.c src/front/blsag.c src/front/elgamal.c build/elg_table.c src/front/threshold.c src/front/sigma.c src/front/claimcom.c src/front/jointr.c src/sha256.c
SECP_TOOL = test/secptool.c src/front/u256.c src/front/field.c src/front/secp256k1.c
SHA_TOOL = test/shatool.c src/sha256.c
# The Wasm runner (Q-S8-7) links the wasmtime C API. A missing file fails the
# build of build/wasmtool, so the gate fails; nothing is downloaded.
WASMTIME ?= /opt/homebrew
WASM_TOOL = test/wasmtool.c src/front/u256.c
JS_TOOL = test/jstool.c src/front/u256.c
WGSL_TOOL = test/wgsltool.c src/front/u256.c
NOTRAP_TOOL = test/notraptool.c
WASMTIME_FILES = $(WASMTIME)/include/wasmtime.h $(WASMTIME)/lib/libwasmtime.dylib
PATH_TOOL = test/pathtool.c $(filter-out src/front/front.c,$(FRONT))
RUN_TOOL = test/runtool.c $(FRONT)
MCP_TOOL = test/mcptool.c
SKILL_TOOL = test/skilltool.c
TOK_TOOL = test/tokcount.c src/sha256.c
HEADERS = $(wildcard src/*.h src/front/*.h)

.PHONY: build check check-clang clean gpu-check tokens

build: build/langc build/fronttool build/blsagtool build/ringsigtool build/claimtool build/elgamaltool build/thresholdtool build/dkgtool build/sigmatool build/frosttool build/ballottool build/transfertool build/withdrawtool build/jointrtool build/secptool build/shatool build/pathtool build/runtool build/wasmtool build/jstool build/wgsltool build/mcptool build/notraptool build/skilltool build/tokcount

build/domain.c: domain/domain.lang gen/embed.c
	mkdir -p build
	$(TCC) -run gen/embed.c domain/domain.lang build/domain.c

build/elg_table.c: gen/elgtable.c src/front/u256.c src/front/field.c src/front/secp256k1.c $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) src/front/u256.c src/front/field.c src/front/secp256k1.c -run gen/elgtable.c build/elg_table.c

build/langc: $(SRC) $(HEADERS) build/domain.c
	$(TCC) $(CFLAGS) -o build/langc $(SRC) build/domain.c

build/fronttool: $(FRONT_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/fronttool $(FRONT_TOOL)

build/blsagtool: $(BLSAG_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/blsagtool $(BLSAG_TOOL)

build/ringsigtool: $(RINGSIG_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/ringsigtool $(RINGSIG_TOOL)

build/claimtool: $(CLAIM_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/claimtool $(CLAIM_TOOL)

build/elgamaltool: $(ELGAMAL_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/elgamaltool $(ELGAMAL_TOOL)

build/thresholdtool: $(THRESHOLD_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/thresholdtool $(THRESHOLD_TOOL)

build/dkgtool: $(DKG_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/dkgtool $(DKG_TOOL)

build/sigmatool: $(SIGMA_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/sigmatool $(SIGMA_TOOL)

build/frosttool: $(FROST_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/frosttool $(FROST_TOOL)

build/ballottool: $(BALLOT_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/ballottool $(BALLOT_TOOL)

build/transfertool: $(TRANSFER_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/transfertool $(TRANSFER_TOOL)

build/withdrawtool: $(WITHDRAW_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/withdrawtool $(WITHDRAW_TOOL)

build/jointrtool: $(JOINTR_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/jointrtool $(JOINTR_TOOL)

build/secptool: $(SECP_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/secptool $(SECP_TOOL)

build/shatool: $(SHA_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/shatool $(SHA_TOOL)

build/pathtool: $(PATH_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/pathtool $(PATH_TOOL)

build/runtool: $(RUN_TOOL) $(HEADERS) build/domain.c
	$(TCC) $(CFLAGS) -o build/runtool $(RUN_TOOL) build/domain.c

build/wasmtool: $(WASM_TOOL) $(HEADERS) $(WASMTIME_FILES)
	mkdir -p build
	$(TCC) $(CFLAGS) -I$(WASMTIME)/include -o build/wasmtool $(WASM_TOOL) $(WASMTIME)/lib/libwasmtime.dylib

build/jstool: $(JS_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/jstool $(JS_TOOL)

build/wgsltool: $(WGSL_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/wgsltool $(WGSL_TOOL)

build/notraptool: $(NOTRAP_TOOL)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/notraptool $(NOTRAP_TOOL)

build/jstest: test/jstest.c
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/jstest test/jstest.c

build/entrytest: test/entrytest.c src/wasm.c src/js.c src/wgsl.c src/sha256.c
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/entrytest test/entrytest.c src/wasm.c src/js.c src/wgsl.c src/sha256.c

build/mcptool: $(MCP_TOOL)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/mcptool $(MCP_TOOL)

build/skilltool: $(SKILL_TOOL)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/skilltool $(SKILL_TOOL)

build/tokcount: $(TOK_TOOL) $(HEADERS)
	mkdir -p build
	$(TCC) $(CFLAGS) -o build/tokcount $(TOK_TOOL)

check-clang: build/domain.c build/elg_table.c
	$(CC) $(CLANG_FLAGS) $(SRC) build/domain.c
	$(CC) $(CLANG_FLAGS) $(FRONT_TOOL)
	$(CC) $(CLANG_FLAGS) $(BLSAG_TOOL)
	$(CC) $(CLANG_FLAGS) $(RINGSIG_TOOL)
	$(CC) $(CLANG_FLAGS) $(CLAIM_TOOL)
	$(CC) $(CLANG_FLAGS) $(ELGAMAL_TOOL)
	$(CC) $(CLANG_FLAGS) $(THRESHOLD_TOOL)
	$(CC) $(CLANG_FLAGS) $(DKG_TOOL)
	$(CC) $(CLANG_FLAGS) $(SIGMA_TOOL)
	$(CC) $(CLANG_FLAGS) $(FROST_TOOL)
	$(CC) $(CLANG_FLAGS) $(BALLOT_TOOL)
	$(CC) $(CLANG_FLAGS) $(TRANSFER_TOOL)
	$(CC) $(CLANG_FLAGS) $(WITHDRAW_TOOL)
	$(CC) $(CLANG_FLAGS) $(JOINTR_TOOL)
	$(CC) $(CLANG_FLAGS) $(SECP_TOOL)
	$(CC) $(CLANG_FLAGS) $(SHA_TOOL)
	$(CC) $(CLANG_FLAGS) $(PATH_TOOL)
	$(CC) $(CLANG_FLAGS) $(RUN_TOOL) build/domain.c
	$(CC) $(CLANG_FLAGS) -isystem $(WASMTIME)/include $(WASM_TOOL)
	$(CC) $(CLANG_FLAGS) $(JS_TOOL)
	$(CC) $(CLANG_FLAGS) $(WGSL_TOOL)
	$(CC) $(CLANG_FLAGS) test/jstest.c
	$(CC) $(CLANG_FLAGS) test/entrytest.c
	$(CC) $(CLANG_FLAGS) $(MCP_TOOL)
	$(CC) $(CLANG_FLAGS) $(SKILL_TOOL)
	$(CC) $(CLANG_FLAGS) $(TOK_TOOL)

check: build/langc build/fronttool build/blsagtool build/ringsigtool build/claimtool build/elgamaltool build/thresholdtool build/dkgtool build/sigmatool build/frosttool build/ballottool build/transfertool build/withdrawtool build/jointrtool build/secptool build/shatool build/pathtool build/runtool build/wasmtool build/jstool build/wgsltool build/mcptool build/notraptool build/skilltool build/tokcount build/jstest build/entrytest check-clang
	sh test/gate.sh
	sh test/run.sh
	sh test/review.sh
	build/fronttool
	build/blsagtool
	build/ringsigtool
	build/claimtool
	build/elgamaltool
	build/thresholdtool
	build/dkgtool
	build/sigmatool
	build/frosttool
	build/ballottool
	build/transfertool
	build/withdrawtool
	build/jointrtool
	build/secptool
	build/shatool
	build/pathtool
	build/runtool
	build/langc --kit build test/wasm/hash.lang -o build/wasm-hash.wasm
	build/langc --kit abi test/wasm/hash.lang --text > build/wasm-hash.abi
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/hash.txt | build/wasmtool build/wasm-hash.wasm build/wasm-hash.abi > build/wasm-hash.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/hash.txt | cmp -s - build/wasm-hash.out && echo "wasm regressions: passed" || { echo "FAIL wasm regressions: build/wasm-hash.out is not the RESULT text of test/wasm/hash.txt"; exit 1; }
	build/langc --kit build test/wasm/secp.lang -o build/wasm-secp.wasm
	build/langc --kit abi test/wasm/secp.lang --text > build/wasm-secp.abi
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/secp.txt | build/wasmtool build/wasm-secp.wasm build/wasm-secp.abi > build/wasm-secp.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/secp.txt | cmp -s - build/wasm-secp.out && echo "wasm regressions: passed" || { echo "FAIL wasm regressions: build/wasm-secp.out is not the RESULT text of test/wasm/secp.txt"; exit 1; }
	build/langc --kit build test/wasm/traps.lang -o build/wasm-traps.wasm
	build/langc --kit abi test/wasm/traps.lang --text > build/wasm-traps.abi
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/traps.txt | build/wasmtool build/wasm-traps.wasm build/wasm-traps.abi > build/wasm-traps.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/traps.txt | cmp -s - build/wasm-traps.out || { echo "FAIL trap regressions: Wasm output differs"; exit 1; }
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/traps.txt | while IFS= read -r line; do set -- $$line; build/langc --kit eval test/wasm/traps.lang "$$@" 2>/dev/null || :; done > build/eval-traps.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/traps.txt | cmp -s - build/eval-traps.out && echo "trap regressions: passed" || { echo "FAIL trap regressions: evaluator output differs"; exit 1; }
	build/langc --kit build test/wasm/hash.lang --js build/js-hash.mjs
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/hash.txt | build/jstool build/js-hash.mjs build/wasm-hash.abi > build/js-hash.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/hash.txt | cmp -s - build/js-hash.out && echo "js regressions: passed" || { echo "FAIL js regressions: build/js-hash.out is not the RESULT text of test/wasm/hash.txt"; exit 1; }
	build/langc --kit build test/wasm/secp.lang --js build/js-secp.mjs
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/secp.txt | build/jstool build/js-secp.mjs build/wasm-secp.abi > build/js-secp.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/secp.txt | cmp -s - build/js-secp.out && echo "js regressions: passed" || { echo "FAIL js regressions: build/js-secp.out is not the RESULT text of test/wasm/secp.txt"; exit 1; }
	build/langc --kit build test/wasm/traps.lang --js build/js-traps.mjs
	awk -F ' => ' '/^[^#]/ {print $$1}' test/wasm/traps.txt | build/jstool build/js-traps.mjs build/wasm-traps.abi > build/js-traps.out
	awk -F ' => ' '/^[^#]/ {print $$2}' test/wasm/traps.txt | cmp -s - build/js-traps.out && echo "js regressions: passed" || { echo "FAIL js regressions: build/js-traps.out is not the RESULT text of test/wasm/traps.txt"; exit 1; }
	build/langc --kit build test/js/names.lang --js 'build/js-names #?%.mjs'
	build/langc --kit abi test/js/names.lang --text > build/js-names.abi
	build/jstest
	build/entrytest
	build/langc --kit abi test/ir/transp.lang --text > build/transp.abi
	printf 'moved (nat) -> nat\n' | cmp -s - build/transp.abi || { echo "FAIL ABI: checked signatures must be available independently of lowering"; exit 1; }
	build/tokcount --check docs/TOKEN-BASELINE.md
	build/tokcount --estimate > build/tokens-estimate.md
	awk '/^<!-- tokcount end -->/ {p = 0} p; /^<!-- tokcount begin -->/ {p = 1}' docs/TOKEN-BASELINE.md | cmp -s - build/tokens-estimate.md && echo "token estimate: passed" || { echo "FAIL tokens: the estimate block of docs/TOKEN-BASELINE.md is not the build/tokcount --estimate output"; exit 1; }

# S11 (A6, Q-S11-1 (a), Q-S11-2 (a), Q-S11-9 (a)): the counts of
# docs/TOKEN-BASELINE.md. Run it outside the sandbox: it builds the Rust crate
# and, with ANTHROPIC_API_KEY set, calls the Anthropic API. The offline part
# runs with no key: each producer run (langc --kit eval, the Python program,
# the Rust bin) adds 1 row `PRODUCER RC` to build/tokens/G.rc, and
# `build/tokcount --outputs` refuses a producer that failed or printed other
# bytes (Q-S11-4 (a)). The key test follows that row. It is not in check;
# check runs the offline `build/tokcount --check` and compares the estimate
# block of the report with the `build/tokcount --estimate` output (Q-S11-1
# (a), Q-S11-8 (a)). A `make tokens` run that replaces the estimate block
# must also remove that compare.
TOKEN_API = https://api.anthropic.com/v1
TOKEN_HEADERS = -H "x-api-key: $$ANTHROPIC_API_KEY" -H "anthropic-version: 2023-06-01"
TOKEN_PROGRAMS = g1-holder g2-transfer g3-distribute g4-amend g5-treasury
TOKEN_EVALS = g1-holder:g1Dist g2-transfer:trL2 g2-transfer:trFromBare g3-distribute:g3Dist g4-amend:boxYY g5-treasury:g5DistD g5-treasury:g5Tr
TOKEN_FILES = $(foreach g,$(TOKEN_PROGRAMS),examples/skill/$(g).lang test/baseline/$(g).py test/baseline/rust/src/bin/$(firstword $(subst -, ,$(g))).rs)
RUST_BUILD ?= cargo build -j 2
TOKEN_RUST_TARGET = $(abspath test/baseline/rust/target)

tokens: build/langc build/tokcount
	@set -e; \
	mkdir build/tokens.lock || { echo "FAIL tokens: cannot acquire build/tokens.lock" >&2; exit 1; }; \
	trap 'rmdir build/tokens.lock' EXIT; \
	trap 'exit 1' HUP INT TERM; \
	rm -rf build/tokens; \
	mkdir -p build/tokens; \
	{ date -u +%Y-%m-%dT%H:%M:%SZ; python3 --version; rustc --version; cargo --version; } > build/tokens/versions.txt; \
	(cd test/baseline/rust && $(RUST_BUILD) --locked --target-dir "$(TOKEN_RUST_TARGET)"); \
	for row in $(TOKEN_EVALS); do \
		g=$${row%%:*}; status=0; \
		build/langc --kit eval examples/skill/$$g.lang $${row#*:} >> build/tokens/$$g.want || status=$$?; \
		echo "langc $$status" >> build/tokens/$$g.rc; \
	done; \
	for g in $(TOKEN_PROGRAMS); do \
		status=0; python3 -I test/baseline/$$g.py > build/tokens/$$g.py.out || status=$$?; \
		echo "python $$status" >> build/tokens/$$g.rc; \
		status=0; "$(TOKEN_RUST_TARGET)/debug/$${g%%-*}" > build/tokens/$$g.rs.out || status=$$?; \
		echo "rust $$status" >> build/tokens/$$g.rc; \
	done; \
	build/tokcount --outputs build/tokens; \
	test -n "$$ANTHROPIC_API_KEY" || { echo "FAIL tokens: ANTHROPIC_API_KEY is not set"; exit 1; }; \
	curl -sS --fail-with-body $(TOKEN_HEADERS) "$(TOKEN_API)/models?limit=1000" -o build/tokens/models.json; \
	build/tokcount --model build/tokens/models.json > build/tokens/model.txt; \
	model=$$(cut -d ' ' -f 1 build/tokens/model.txt); \
	for f in frame $(TOKEN_FILES); do \
		n=$${f##*/}; \
		if [ "$$f" = frame ]; then set --; else set -- "$$f"; fi; \
		build/tokcount --request "$$model" "$$@" > build/tokens/$$n.req.json; \
		curl -sS --fail-with-body $(TOKEN_HEADERS) -H "content-type: application/json" --data-binary @build/tokens/$$n.req.json "$(TOKEN_API)/messages/count_tokens" -o build/tokens/$$n.json; \
	done; \
	build/tokcount --table build/tokens > build/tokens/table.md; \
	cat build/tokens/model.txt build/tokens/versions.txt build/tokens/table.md

clean:
	rm -rf build

# S10: the WebGPU rows of test/gate.sh. Run it outside the sandbox (deno needs
# a GPU adapter).
gpu-check: build build/jstest build/entrytest check-clang
	sh test/gate.sh gpu
	build/entrytest --gpu
