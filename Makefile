.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2091 demo
serve: build
	./bin/ara2091 serve
grafico: build
	./bin/ara2091 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2091 grafico /tmp/ara2091-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2091-grafico-check.svg
	./bin/ara2091 demo > /dev/null
	./bin/ara2091 curate exemplo/obras.json > /dev/null
clean:
	cargo clean
