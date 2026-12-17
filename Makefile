.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1263 demo
serve: build
	./bin/ara1263 serve
grafico: build
	./bin/ara1263 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1263 grafico /tmp/ara1263-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1263-grafico-check.svg
	./bin/ara1263 demo > /dev/null
	./bin/ara1263 analyze exemplo/contratos.json > /dev/null
clean:
	cargo clean
