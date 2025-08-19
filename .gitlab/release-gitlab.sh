#!/bin/bash

###############
# git helpers #
###############

function git_current_hash() {
    git rev-parse --short HEAD
}

#################
# crate helpers #
#################

function crate_name() {
    local dir="$1"

    tq -f "${dir}/Cargo.toml" "package.name"
}

function crate_version() {
    local dir="$1"

    tq -f "${dir}/Cargo.toml" "package.version"
}

##################
# gitlab helpers #
##################

function gitlab_release_version() {
    echo -n "v$(crate_version line-protocol)"
}

function gitlab_release_name() {
    echo -n "Line Protocol $(gitlab_release_version)"
}

function gitlab_release_description() {
    echo "This release contains the following crates."
    echo ""
    echo "| Crate                                  | Version                                   |"
    echo "|:---------------------------------------|:------------------------------------------|"
    echo "| \`$(crate_name line-protocol)\`        | \`$(crate_version line-protocol)\`        |"
    echo "| \`$(crate_name line-protocol-derive)\` | \`$(crate_version line-protocol-derive)\` |"
}

function gitlab_release() {
    glab config set token "${GITLAB_RELEASE_TOKEN}"
    glab release create "$(gitlab_release_version)" \
        --name "$(gitlab_release_name)" \
        --notes "$(gitlab_release_description)" \
        --ref "$(git_current_hash)"
}

##############
# entrypoint #
##############

set -e
cd "$(dirname "$0")/.." || exit 1

gitlab_release
