#!/bin/sh
# op get for an Entity without fields: the output passes as is.
[ "$1" = "r-1" ] && echo '{"anything":{"goes":[1,2,3]},"id":"r-1"}' || echo null
