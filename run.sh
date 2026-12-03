#!/usr/bin/env bash

SIZE="-geometry 160x48"
TITLE="-T DesignPaterns"

FONT="-fa \"Monospace\" -fs 11"

BIN_PATH="/home/ribarski/RustLearn/DesignPaterns/target/release/DesignPaterns"
COMMAND="\"$BIN_PATH\""

cargo build --release;
xterm $SIZE $TITLE $FONT -fg white -bg gray15 -e $COMMAND
