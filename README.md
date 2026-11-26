# lights project

Using this as a means of getting familiar with rust lang and cross compiling for aarch64 on x86_64.

cargo clean - remove all target files ~ 6000 files and 4GB for x64 and arm targets
cargo build - from scratch for both targets 1m 45s
cargo run  --target=x86_64-unknown-linux-gnu for running on x86 dev laptop

To copy executable to raspi:
jonb@ryzen7040:~/rs/lights/target/aarch64-unknown-linux-gnu/debug$ scp lights jonb@192.168.40.249:/home/jonb/rsx/
(requires pwd E....5)

To check raspian wifi credentials:
nmtui

# Hardware spec
Raspberry Pi 4 Model B  
5V 3A AC adapter
Serial interface options:
1. AB Electronics RS485 serial interface development board hard wired to DMX 3-pin female connector  
2. Any USB to DMX adapter cable that uses FTDI FT232 chip
