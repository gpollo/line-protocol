FROM rust:1.89-trixie
ENV DEBIAN_FRONTEND=noninteractive TZ=America/Montreal
RUN apt update -y \
 && apt install glab \
 && until rustup component add clippy; do echo; done \
 && until rustup component add rustfmt; do echo; done \
 && cargo install tomlq@0.1.6 --locked \
 && cargo install cargo-audit@0.21.2 --locked \
 && cargo install cargo-llvm-cov@0.6.18 --locked
