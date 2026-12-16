# ARA 999 — Central Suprema de Inteligência
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara999 demo

grafico: build
	./bin/ara999 grafico assets/grafico.svg

serve: build
	./bin/ara999 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara999 grafico /tmp/grafico-999.svg
	diff assets/grafico.svg /tmp/grafico-999.svg

clean:
	cargo clean
