.PHONY: build test demo grafico serve assets check clean
build:
	cargo build
test:
	cargo test
demo:
	./bin/ara1687 demo
grafico:
	./bin/ara1687 grafico assets/grafico.svg
serve:
	./bin/ara1687 serve
assets:
	python3 tools/make_assets.py
check: test
	cp assets/grafico.svg .grafico.before
	./bin/ara1687 grafico assets/grafico.svg
	diff .grafico.before assets/grafico.svg
	rm -f .grafico.before
	./bin/ara1687 demo > /dev/null
	./bin/ara1687 calc exemplo/entrada.json > /dev/null
clean:
	rm -rf target
