all: clean
	cargo build -r
	mv ./target/release/Compiler kompilator
clean:
	rm -f compiler
	cargo clean