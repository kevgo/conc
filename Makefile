# run-that-app version to use
RTA_VERSION = 0.36.0
TRIDENT_VERSION = 0.2.1

ifeq ($(OS),Windows_NT)
  EXE = .exe
else
  EXE =
endif

RTA          = tools/rta@$(RTA_VERSION)$(EXE)
TRIDENT      = tools/trident@$(TRIDENT_VERSION)$(EXE)
DPRINT       = $(RTA) dprint
GHERKIN_LINT = $(NPM) exec --yes gherkin-lint
GHOKIN       = $(RTA) ghokin
NPM          = $(RTA) npm
RUMDL        = $(RTA) rumdl
TAPLO        = $(RTA) taplo

build:  # builds the codebase
	cargo build

contest: ${RTA}  # runs contest
	$(RTA) contest

cuke: build  # runs all end-to-end tests
	cargo test --test=cucumber

cukethis: build  # runs only end-to-end tests with a @this tag
	cargo test --test cucumber -- -t @this

cukewin: build  # runs all end-to-end tests without the @unix tag
	cargo test --test cucumber -- -t 'not @unix'

fix: ${TRIDENT} ${RTA}  # auto-corrects issues
	${TRIDENT} fix

full: ${TRIDENT} ${RTA}  # runs all automations
	${TRIDENT} full

help:  # shows all available Make commands
	cat Makefile | grep '^[^ ]*:' | grep -v '.PHONY' | grep -v '.SILENT:' | grep '#' | grep -v help | sed 's/:.*#/#/' | column -s "#" -t

install:  # installs this tool on the local machine
	cargo install --locked --path .

lint: ${TRIDENT} ${RTA}  # runs all linters
	${TRIDENT} lint

ps: fix test  # runs all automations

setup: ${RTA}  # install development dependencies on this computer
	rustup component add clippy
	rustup toolchain add nightly
	rustup component add rustfmt --toolchain nightly
	${NPM} ci

test: fix unit lint cuke  # runs all tests

testwin: fix unit lint cukewin  # runs all tests on Windows

todo:  # displays all TODO items
	@git grep --color=always --line-number TODO ':!target' | grep -v Makefile

unit:  # runs the unit tests
	cargo test --locked
	cargo test -p test_helpers

update:  # updates the dependencies
	cargo install cargo-edit cargo-machete
	cargo machete
	cargo upgrade
	cargo update
	cargo audit
	${RTA} --update

# --- HELPER TARGETS --------------------------------------------------------------------------------------------------------------------------------

${RTA}:
	@rm -f tools/rta*
	@(cd tools && curl https://raw.githubusercontent.com/kevgo/run-that-app/main/download.sh | sh -s -- --version ${RTA_VERSION} --name rta@${RTA_VERSION})
	@ln -s rta@${RTA_VERSION}${EXE} tools/rta${EXE}

${TRIDENT}:
	@rm -f tools/trident*
	@(cd tools && curl https://raw.githubusercontent.com/kevgo/trident/main/download.sh | sh -s -- --version ${TRIDENT_VERSION} --name trident@${TRIDENT_VERSION})
	@ln -s trident@${TRIDENT_VERSION}${EXE} tools/trident${EXE}


.DEFAULT_GOAL := help
.SILENT:
