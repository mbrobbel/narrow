#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

if [[ -z ${CUDA_HOME:-} ]]; then
    CUDA_HOME=$(pixi exec --spec 'cuda-nvcc=13.0' --spec 'cuda-cudart-dev=13.0' \
        --spec 'libcurand-dev=10.4' --spec 'libclang=21' --spec 'clang=21' \
        --spec 'llvm-tools=21' -- printenv CONDA_PREFIX)
    export LIBCLANG_PATH="${LIBCLANG_PATH:-$CUDA_HOME/lib}"
fi
export CUDA_HOME CUDA_TOOLKIT_PATH="$CUDA_HOME"
export PATH="$CUDA_HOME/bin:$PATH"
export LD_LIBRARY_PATH="$CUDA_HOME/targets/x86_64-linux/lib:$CUDA_HOME/nvvm/lib64:$CUDA_HOME/lib:${LD_LIBRARY_PATH:-}"

rev=0dec1d50463b36dc9b6de4edd6bb2f51d319be9d
cli="$PWD/target/cargo-oxide-$rev"
if [[ ! -x "$cli/bin/cargo-oxide" ]]; then
    cargo install --locked --debug --root "$cli" \
        --git https://github.com/mbrobbel/cuda-rust.git --rev "$rev" cargo-oxide
fi
export PATH="$cli/bin:$PATH"

cargo oxide run "$@"
