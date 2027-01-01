# Publication uses an isolated admitted renderer and source-bound verification.
DOCS_PUBLICATION_SHARED := $(BIJUX_UI_ROOT)/v1/shared/bijux-docs
DOCS_PUBLICATION_PYTHON := $(abspath artifacts/docs/publication/python/bin/python)
DOCS_PUBLICATION_SITE_URL := https://bijux.io/bijux-atlas/
DOCS_PUBLICATION_SITE_DIR := artifacts/docs/site
DOCS_PUBLICATION_BUILDER := $(DOCS_PUBLICATION_SHARED)/tooling/security/publication_builder.py

.PHONY: gh-docs-install gh-docs-build gh-docs-verify

gh-docs-install: bijux-ui-source ## Install the frozen documentation publication renderer
	@test -n "$${BIJUX_UI_ROOT:-}" || { echo "Accepted UI checkout required" >&2; exit 1; }
	@python3 "$(DOCS_PUBLICATION_SHARED)/tooling/security/install_publication_renderer.py" --recipe history --python python3

gh-docs-build: bijux-ui-source ## Build and qualify the exact production documentation artifact
	@bash -euo pipefail -c '\
	  test "$${DOCS_BUILD_SITE_URL:-$(DOCS_PUBLICATION_SITE_URL)}" = "$(DOCS_PUBLICATION_SITE_URL)" || { echo "Exact production documentation URL required" >&2; exit 1; }; \
	  test "$${DOCS_SITE_DIR:-$(DOCS_PUBLICATION_SITE_DIR)}" = "$(DOCS_PUBLICATION_SITE_DIR)" || { echo "Exact production documentation artifact required" >&2; exit 1; }; \
	  export SITE_URL="$(DOCS_PUBLICATION_SITE_URL)" PYTHONDONTWRITEBYTECODE=1; \
	  test -n "$${BIJUX_UI_ROOT:-}" || { echo "Accepted UI checkout required" >&2; exit 1; }; \
	  bash "$${BIJUX_UI_ROOT}/v1/tooling/sync_docs.sh" --check; \
	  SITE_URL="$(DOCS_PUBLICATION_SITE_URL)" "$(DOCS_PUBLICATION_PYTHON)" "$(DOCS_PUBLICATION_BUILDER)" capture --site-url "$(DOCS_PUBLICATION_SITE_URL)" --site-dir "$(DOCS_PUBLICATION_SITE_DIR)" --config mkdocs.yml --build-command "make gh-docs-build" --verify-command "make gh-docs-verify"; \
	  SITE_URL="$(DOCS_PUBLICATION_SITE_URL)" "$(DOCS_PUBLICATION_PYTHON)" "$(DOCS_PUBLICATION_BUILDER)" render --config mkdocs.yml --site-url "$(DOCS_PUBLICATION_SITE_URL)" --site-dir "$(DOCS_PUBLICATION_SITE_DIR)"; \
	  $(MAKE) --no-print-directory docs-render-check docs-hygiene DOCS_SITE_DIR="$(DOCS_PUBLICATION_SITE_DIR)"; \
	  SITE_URL="$(DOCS_PUBLICATION_SITE_URL)" "$(DOCS_PUBLICATION_PYTHON)" "$(DOCS_PUBLICATION_BUILDER)" admit --site-dir "$(DOCS_PUBLICATION_SITE_DIR)" --site-url "$(DOCS_PUBLICATION_SITE_URL)";'

gh-docs-verify: bijux-ui-source ## Reconstruct accepted source and verify the publication artifact
	@SITE_URL="$(DOCS_PUBLICATION_SITE_URL)" "$(DOCS_PUBLICATION_PYTHON)" "$(DOCS_PUBLICATION_BUILDER)" verify
