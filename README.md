Autor:
Jakub Piech 268499

Wymagania:
rust toolchain https://rust-lang.org/tools/install/

Uruchomienie:
$ make
$ ./kompilator <input_file> <output_file>

Pliki:
/src
    main.rs - Głowny plik uruchamiający program, obsługuje błędy
    assembler.rs - Interpretuje cały kod na ASM
    ast.rs - Definicja ast
    lexparse.lalrpop - lexer/parser

Cargo.toml - konfiguracja dla rusta
build.rs - skrypt do skompilowania lalrpop
Makefile - Kompiluje program i przenosi do glownego katalogu



