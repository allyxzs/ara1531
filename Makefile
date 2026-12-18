.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1531 demo
serve: build
	./bin/ara1531 serve
grafico: build
	./bin/ara1531 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1531 grafico /tmp/ara1531-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1531-grafico-check.svg
	./bin/ara1531 demo > /dev/null
	./bin/ara1531 analyze exemplo/titulos.json > /dev/null
clean:
	cargo clean
