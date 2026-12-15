#!/bin/sh
# More than 1 MiB on standard output.
i=0
while [ $i -lt 1100 ]; do printf '%01024d\n' 0; i=$((i+1)); done
