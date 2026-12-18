.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1723 demo
serve: build
	./bin/ara1723 serve
grafico: build
	./bin/ara1723 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1723 grafico /tmp/ara1723-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1723-grafico-check.svg
	./bin/ara1723 demo > /dev/null
	./bin/ara1723 match exemplo/partida.json > /dev/null
clean:
	cargo clean
