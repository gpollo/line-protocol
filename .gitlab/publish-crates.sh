#!/bin/bash

#################
# cargo helpers #
#################

function cargo() {
    >&2 echo " "
    >&2 echo '$' cargo "$@"
    >&2 echo " "

    command cargo "$@"
}

function cargo_login() {
    cargo login "${CRATES_IO_TOKEN}"
}

#################
# crate helpers #
#################

function crate_name() {
    local dir="$1"

    crate_name=$(tq -f "${dir}/Cargo.toml" "package.name")
    crate_version=$(tq -f "${dir}/Cargo.toml" "package.version")

    echo -n "${crate_name}@${crate_version}"
}

function crate_version() {
    local dir="$1"

    tq -f "${dir}/Cargo.toml" "package.version"
}

function crate_released() {
    local dir="$1"
    local url="https://crates.io/api/v1/crates/$(crate_name "${dir}")"
    local endpoint="/api/v1/crates/$(crate_name "${dir}")/$(crate_version "${dir}")"

    curl -s "${url}" | jq | grep -i version | grep "${endpoint}" > /dev/null
}

function crate_publish() {
    local dir="$1"

    if grep -- "-pre" < "${dir}/Cargo.toml" > /dev/null; then
        echo " "
        echo "crate $(crate_name "${dir}") is not ready for release"
        echo " "
        return
    fi

    if ! crate_released "${dir}"; then
        pushd "${dir}"
        cargo publish "${@:2}"
        popd
    fi
}

##############
# entrypoint #
##############

set -e
cd "$(dirname "$0")" || exit 1

cp ../README.md ../line-protocol/README.md
sed -i 's#../../README.md#../README.md#g' ../line-protocol/src/lib.rs

cargo_login
crate_publish ../line-protocol-derive
crate_publish ../line-protocol --allow-dirty