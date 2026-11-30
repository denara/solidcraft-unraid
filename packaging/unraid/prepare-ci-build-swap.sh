#!/usr/bin/env bash
# A hosted runner can tear down this swap file with the VM after the job.
set -euo pipefail

gib=$((1024 * 1024 * 1024))
docker_root=$(docker info --format '{{.DockerRootDir}}')
docker_device=$(stat -c '%d' "$docker_root")
workspace_device=$(stat -c '%d' "$GITHUB_WORKSPACE")

for size in 8 4; do
    for directory in /mnt "$RUNNER_TEMP"; do
        if [[ ! -d "$directory" ]] || { [[ "$directory" == /mnt ]] && ! mountpoint -q "$directory"; }; then
            continue
        fi
        device=$(stat -c '%d' "$directory")
        reserve=2
        if [[ "$device" == "$docker_device" || "$device" == "$workspace_device" ]]; then
            reserve=14
        fi
        available=$(df -B1 --output=avail "$directory" | awk 'NR == 2 { print $1 }')
        printf '%s: %s bytes free, %s GiB reserve, %s GiB requested\n' "$directory" "$available" "$reserve" "$size"
        if (( available < (reserve + size) * gib )); then
            continue
        fi

        swap_dir=$(sudo mktemp -d "$directory/solidcraft-swap.XXXXXX")
        swap_file="$swap_dir/build.swap"
        trap 'sudo rm -f -- "$swap_file"; sudo rmdir -- "$swap_dir"' EXIT

        sudo install -m 600 /dev/null "$swap_file"
        sudo dd if=/dev/zero of="$swap_file" bs=1M count="$((size * 1024))" conv=fsync status=none
        sudo mkswap "$swap_file"
        sudo swapon "$swap_file"

        # From here the file must stay until the disposable VM shuts down.
        trap - EXIT
        swapon --show=NAME --noheadings --raw | grep -Fx -- "$swap_file"
        awk '/^pswpout / { print $2 }' /proc/vmstat > "$RUNNER_TEMP/solidcraft-swap-pages-before"
        free -h
        exit 0
    done
done

printf '%s\n' 'Unable to allocate at least 4 GiB of build swap while preserving runner disk space.' >&2
exit 1
