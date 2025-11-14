diff <(free -c 3 -t) <(./target/debug/free-rs -c 3 -t)

diff <(free -c 3 -w) <(./target/debug/free-rs -c 3 -w)

diff <(free -c 3 -l) <(./target/debug/free-rs -c 3 -l)

diff <(free -s 1 -c 3 -t) <(./target/debug/free-rs -s 1 -c 3 -t)

diff <(free -s 1 -c 3 -w) <(./target/debug/free-rs -s 1 -c 3 -w)

diff <(free -s 1 -c 3 -l) <(./target/debug/free-rs -s 1 -c 3 -l)

diff <(free -b -s 1 -c 3) <(./target/debug/free-rs -b -s 1 -c 3)

diff <(free -k -s 1 -c 3) <(./target/debug/free-rs -k -s 1 -c 3)

diff <(free -m -s 1 -c 3) <(./target/debug/free-rs -m -s 1 -c 3)

diff <(free -g -s 1 -c 3) <(./target/debug/free-rs -g -s 1 -c 3)

diff <(free -h -s 1 -c 3) <(./target/debug/free-rs -h -s 1 -c 3)

diff <(free --si -s 1 -c 3) <(./target/debug/free-rs --si -s 1 -c 3)

diff <(free -t -w -l) <(./target/debug/free-rs -t -w -l)

diff <(free -c 3 -t -w) <(./target/debug/free-rs -c 3 -t -w)

diff <(free -c 3 -t -l) <(./target/debug/free-rs -c 3 -t -l)

diff <(free -c 3 -w -l) <(./target/debug/free-rs -c 3 -w -l)

diff <(free -s 1 -c 3 -t -w) <(./target/debug/free-rs -s 1 -c 3 -t -w)

diff <(free -s 1 -c 3 -t -l) <(./target/debug/free-rs -s 1 -c 3 -t -l)

diff <(free -s 1 -c 3 -w -l) <(./target/debug/free-rs -s 1 -c 3 -w -l)

diff <(free -b -t -w -l) <(./target/debug/free-rs -b -t -w -l)

diff <(free -k -t -w -l) <(./target/debug/free-rs -k -t -w -l)

diff <(free -m -t -w -l) <(./target/debug/free-rs -m -t -w -l)

diff <(free -g -t -w -l) <(./target/debug/free-rs -g -t -w -l)

diff <(free -h -t -w -l) <(./target/debug/free-rs -h -t -w -l)

diff <(free --si -t -w -l) <(./target/debug/free-rs --si -t -w -l)

diff <(free -b -s 1 -c 3 -t) <(./target/debug/free-rs -b -s 1 -c 3 -t)

diff <(free -b -s 1 -c 3 -w) <(./target/debug/free-rs -b -s 1 -c 3 -w)

diff <(free -b -s 1 -c 3 -l) <(./target/debug/free-rs -b -s 1 -c 3 -l)

diff <(free -b -s 1 -c 3 -t -w) <(./target/debug/free-rs -b -s 1 -c 3 -t -w)

diff <(free -b -s 1 -c 3 -t -l) <(./target/debug/free-rs -b -s 1 -c 3 -t -l)

diff <(free -b -s 1 -c 3 -w -l) <(./target/debug/free-rs -b -s 1 -c 3 -w -l)

diff <(free -b -s 1 -c 3 -t -w -l) <(./target/debug/free-rs -b -s 1 -c 3 -t -w -l)

diff <(free -k -s 1 -c 3 -t -w -l) <(./target/debug/free-rs -k -s 1 -c 3 -t -w -l)

diff <(free -m -s 1 -c 3 -t -w -l) <(./target/debug/free-rs -m -s 1 -c 3 -t -w -l)

diff <(free -g -s 1 -c 3 -t -w -l) <(./target/debug/free-rs -g -s 1 -c 3 -t -w -l)

diff <(free -h -s 1 -c 3 -t -w -l) <(./target/debug/free-rs -h -s 1 -c 3 -t -w -l)

diff <(free --si -s 1 -c 3 -t -w -l) <(./target/debug/free-rs --si -s 1 -c 3 -t -w -l)

diff <(free -s 0) <(./target/debug/free-rs -s 0)

diff <(free -s -1) <(./target/debug/free-rs -s -1)

diff <(free -c -1) <(./target/debug/free-rs -c -1)

diff <(free -s 0 -c 1) <(./target/debug/free-rs -s 0 -c 1)

diff <(free -c 0) <(./target/debug/free-rs -c 0)

diff <(free -s 1 -c 0) <(./target/debug/free-rs -s 1 -c 0)

diff <(free -h --si -s 1 -c 3 -t -w -l) <(./target/debug/free-rs -h --si -s 1 -c 3 -t -w -l)

diff <(free --version) <(./target/debug/free-rs --version)

diff <(free --help -h) <(./target/debug/free-rs --help -h)

diff <(free --version -t) <(./target/debug/free-rs --version -t)

diff <(free --help --version) <(./target/debug/free-rs --help --version)
