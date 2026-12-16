# ARA 873 — Ópera & Musical
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara873 demo

serve: build
	./bin/ara873 serve

grafico: build
	./bin/ara873 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara873 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara873 demo > /dev/null
	./bin/ara873 analisar exemplo/libreto.txt > /dev/null

clean:
	cargo clean
	rm -f .grafico-check.svg
