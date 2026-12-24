#!/usr/bin/env bash
# Installs each tool named on the command line, on a GitHub runner: Homebrew's
# on macOS, and on Linux the releases that Homebrew installs, since another
# release of a formatter or a linter reports otherwise. What a download holds
# is checked against a digest before anything runs it.
set -euo pipefail

readonly DOXYGEN=1.18.0
readonly DOXYGEN_SHA256=14fa81bdc34171edb5f1f02b1d60e74802f0439b77fa44e592565d517d72df90
readonly KTLINT=2.0.0
readonly KTLINT_SHA256=863fb449dff3d682a28eef9d00efec86e7da80228a413a11d235eda7472478e5
readonly LLVM=23
readonly LLVM_KEY_SHA256=8b2a587ffd672c4687e7581dad4b2f6c1bb2ad6b480cd9771ba2ff48e0b8c75d

# Downloads the URL $1 to the file $2, whose SHA-256 digest must be $3.
download() {
    curl --fail --silent --show-error --location --retry 3 --output "$2" "$1"
    echo "$3  $2" | sha256sum --check --strict
}

# The release tag that Brewfile.develop names for the crate $1, which cargo
# builds with the lock file of that tag. A binary of the same tag that the
# cache restored is kept.
install_crate() {
    local entry repository tag
    entry=$(grep "^cargo \"$1\", source: " Brewfile.develop)
    repository=$(sed -E 's/.*source: "([^?]+)\?tag=.*/\1/' <<<"$entry")
    tag=$(sed -E 's/.*\?tag=([^"]+)".*/\1/' <<<"$entry")

    cargo install --locked --git "$repository" --tag "$tag" "$1"
}

install_doxygen() {
    download "https://github.com/doxygen/doxygen/releases/download/Release_${DOXYGEN//./_}/doxygen-$DOXYGEN.linux.bin.tar.gz" \
        "$RUNNER_TEMP/doxygen.tar.gz" "$DOXYGEN_SHA256"
    tar --extract --gzip --file "$RUNNER_TEMP/doxygen.tar.gz" --directory "$RUNNER_TEMP"
    echo "$RUNNER_TEMP/doxygen-$DOXYGEN/bin" >>"$GITHUB_PATH"
}

install_ktlint() {
    mkdir -p "$RUNNER_TEMP/ktlint"
    download "https://github.com/ktlint/ktlint/releases/download/$KTLINT/ktlint" \
        "$RUNNER_TEMP/ktlint/ktlint" "$KTLINT_SHA256"
    chmod +x "$RUNNER_TEMP/ktlint/ktlint"
    echo "$RUNNER_TEMP/ktlint" >>"$GITHUB_PATH"
}

# From LLVM's own repository: apt checks each package against the key LLVM
# signs it with, and the key is checked against its digest, so nothing
# unchecked runs as root, as LLVM's installation script would.
install_llvm() {
    local codename
    codename=$(sed -n 's/^VERSION_CODENAME=//p' /etc/os-release)

    download https://apt.llvm.org/llvm-snapshot.gpg.key "$RUNNER_TEMP/llvm.asc" "$LLVM_KEY_SHA256"
    sudo install -D --mode=644 "$RUNNER_TEMP/llvm.asc" /etc/apt/keyrings/llvm.asc
    echo "deb [signed-by=/etc/apt/keyrings/llvm.asc] https://apt.llvm.org/$codename/ llvm-toolchain-$codename-$LLVM main" |
        sudo tee /etc/apt/sources.list.d/llvm.list
    sudo apt-get update
    sudo apt-get install --yes "clang-$LLVM" "clang-format-$LLVM" "clang-tidy-$LLVM" "libclang-rt-$LLVM-dev" "llvm-$LLVM"
    echo "LLVM_HOME=/usr/lib/llvm-$LLVM" >>"$GITHUB_ENV"
}

for tool in "$@"; do
    echo "::group::$tool"

    case "$RUNNER_OS $tool" in
    *" cargo-ndk" | *" diplomat-tool" | *" uniffi-bindgen-react-native" | *" wasm-bindgen-cli") install_crate "$tool" ;;
    "Linux doxygen") install_doxygen ;;
    "Linux ktlint") install_ktlint ;;
    "Linux llvm") install_llvm ;;
    "macOS llvm")
        brew install llvm
        echo "LLVM_HOME=$(brew --prefix llvm)" >>"$GITHUB_ENV"
        ;;
    "macOS doxygen" | "macOS ktlint" | "macOS swiftlint") brew install "$tool" ;;
    *)
        echo "::error::no rule installs $tool on $RUNNER_OS"
        exit 1
        ;;
    esac

    echo "::endgroup::"
done
