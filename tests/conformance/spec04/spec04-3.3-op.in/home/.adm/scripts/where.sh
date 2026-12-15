#!/bin/sh
# Runs in the declaring model's root with ADM_ROOT set to it.
printf '{"adm_root":"%s","cwd":"%s"}\n' "$(basename "$ADM_ROOT")" "$(basename "$(pwd)")"
