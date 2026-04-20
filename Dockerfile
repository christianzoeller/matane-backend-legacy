# syntax=docker/dockerfile:1
FROM golang:1.23 AS prepare-assets
LABEL authors="christianzoeller"
WORKDIR /code/matane-rs/src
ARG kanjidic_xml_path
ARG jmdict_xml_path
COPY ./tools/dictionary-importer .
COPY ${kanjidic_xml_path} ${kanjidic_xml_path}
COPY ${jmdict_xml_path} ${jmdict_xml_path}
RUN go mod download
RUN GOOS=linux go build -C . -ldflags="-s -w" -o ../bin/dictionary-importer
RUN mkdir ../assets
RUN ../bin/dictionary-importer "kanjidic" "${kanjidic_xml_path}" "../assets/kanjidic.json"
RUN ../bin/dictionary-importer "jmdict" "${jmdict_xml_path}" "../assets/jmdict.json"

FROM rust:1.82 AS build
LABEL authors="christianzoeller"
WORKDIR /code/matane-rs/src
COPY . .
COPY ./Cargo.lock ./Cargo.lock
COPY ./Cargo.toml ./Cargo.toml
COPY ./rust-toolchain.toml ./rust-toolchain.toml
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /projects/bin
COPY --from=build /code/matane-rs/src/target/release/matane-rs .
COPY .env /projects/bin/.env
COPY ./templates/. /projects/bin/templates/.

ARG kanjidic_json_path
ARG jmdict_json_path
ARG kradfile_path
ARG radkfile_path
COPY --from=prepare-assets /code/matane-rs/assets/kanjidic.json ${kanjidic_json_path}
COPY --from=prepare-assets /code/matane-rs/assets/jmdict.json ${jmdict_json_path}
COPY ${kradfile_path} ${kradfile_path}
COPY ${radkfile_path} ${radkfile_path}

EXPOSE 8080
ENTRYPOINT [ "/projects/bin/matane-rs", "--port", "8080" ]
