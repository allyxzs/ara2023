.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2023 demo
serve: build
	./bin/ara2023 serve
grafico: build
	./bin/ara2023 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2023 grafico /tmp/ara2023-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2023-grafico-check.svg
	./bin/ara2023 demo > /dev/null
	./bin/ara2023 inspect exemplo/segments.json > /dev/null
clean:
	cargo clean
