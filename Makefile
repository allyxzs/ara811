# ARA 811 — Modelagem 3D
.PHONY: build test demo cena serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara811 demo

cena: build
	./bin/ara811 cena exemplo/cena.txt

serve: build
	./bin/ara811 serve

grafico: build
	./bin/ara811 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara811 grafico /tmp/grafico-811.svg
	diff assets/grafico.svg /tmp/grafico-811.svg

clean:
	cargo clean
