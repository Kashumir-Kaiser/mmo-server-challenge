#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Fixed competition profile: 8 vCPUs, 16 GiB, Linux UDP.
# All settings apply identically to humans and automated players.

# CPU and exact spatial queries.
export TIDE_UDP_IO=2
export TIDE_AOI=auto
export TIDE_AOI_BATCH=64
export TIDE_CELL_BOUNDS=subcell
export TIDE_MEMBERSHIP=mask
export TIDE_MEM_STORAGE=dense
export TIDE_MEM_DEPARTURES=direct
export TIDE_STATE_COUNT=mask
export TIDE_GRID_RECORD=packed
export TIDE_GRID_SORT=radix-fused
export TIDE_GRID_LOOKUP=direct
export TIDE_GRID_PARALLEL=4096
export TIDE_GRID_LIVE=on
export TIDE_WORLD_INDEX=paged
export TIDE_SIM_ITER=simd-parallel
export TIDE_MOVEMENT=specialized
export TIDE_FANOUT=weighted

# Grouped UDP receive and validated session lookups.
export TIDE_RX_BATCH=1
export TIDE_RX_WIDTH=32
export TIDE_RX_ADAPTIVE=on
export TIDE_RX_DESC_REUSE=on
export TIDE_RX_READY_ONLY=on
export TIDE_RX_INDEX=direct
export TIDE_RX_LAZY_LIMITS=on
export TIDE_RX_IDLE_INDEX=on
export TIDE_RX_FAST_FRAME=on
export TIDE_RX_FAST_DATA=on
export TIDE_RX_INBOX_SWAP=on
export TIDE_RX_REORDER_HINT=on

# Asynchronous transmission, bounded queues and allocation reuse.
export TIDE_TX_RING=32
export TIDE_TX_RING_CACHE=on
export TIDE_TX_RING_WAKE_GATE=on
export TIDE_TX_RING_SPARSE=on
export TIDE_TX_RING_COALESCE=on
export TIDE_TX_RING_COMPLETION_BURST=on
export TIDE_TX_RING_DRAIN_ONCE=on
export TIDE_TX_DIRTY_FLUSH=on
export TIDE_TX_SHARDED_POOL=on
export TIDE_TX_SIZE_CLASSES=on
export TIDE_TX_SHARED_CLASSES=on
export TIDE_TX_BATCH_CACHE=8
export TIDE_TX_LAZY_QUEUE=on
export TIDE_TX_DESC=template
export TIDE_TX_SHARED_GSO=on
export TIDE_TX_CONTIG_SEND=on
export TIDE_TX_PLANNED_PACK=on
export TIDE_TX_SINGLE_PACK=on
export TIDE_TX_EARLY_UNLOCK=on
export TIDE_NET_STATS_BATCH=on

# Reliable transport, game state and gameplay worker.
export TIDE_UDP_SPLIT_RELIABLE=on
export TIDE_REL_ACK_FAST=on
export TIDE_REL_ACK_CLEAR=on
export TIDE_REL_SCAN=auto
export TIDE_REL_BODY=inline
export TIDE_REL_EVENT_MOVE=shared
export TIDE_RX_FLAT_REORDER=on
export TIDE_TX_RESEND_HINT=on
export TIDE_FISH_SESSIONS=paged
export TIDE_ACCOUNT_KEYS=raw
export TIDE_PROGRESS_ROWS=sparse
export TIDE_RANK_BOARD=top
export TIDE_FISH_RECYCLE=on
export TIDE_FISH_EVENT_MOVE=on
export TIDE_FISH_TABLES=on

# Four fan-out workers; two grouped receivers and two async senders.
# Let Linux schedule the simulation and event-driven fishing worker.
# Keep PORT and HOTSPOT_SEED supplied by the organizer.
exec ./target/release/tide-server --port "${PORT:-7000}" --terrain terrain.txt --workers 4 --senders 2
