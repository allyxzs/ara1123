.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1123 demo
serve: build
	./bin/ara1123 serve
grafico: build
	./bin/ara1123 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1123 grafico /tmp/ara1123-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1123-grafico-check.svg
	./bin/ara1123 demo > /dev/null
	./bin/ara1123 support exemplo/sessao.json > /dev/null
clean:
	cargo clean
