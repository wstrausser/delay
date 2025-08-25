build:
  cargo run -p xtask -- bundle delay --release
  rm -rf ~/.vst/delay.vst3
  cp -r target/bundled/delay.vst3 ~/.vst/delay.vst3

build-bin:
  cargo build delay --release
