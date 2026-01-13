#!/bin/bash
#SBATCH --partition sapphire,cascade
#SBATCH -A punim1497
#SBATCH --time 4:00:00
#SBATCH --cpus-per-task=4
#SBATCH --job-name="ToMF"
#SBATCH --array=0

date '+%A %W %Y %X'

# --- Config ---
SRC_raw="/data/scratch/projects/punim1497/abm/"$name"/"
CID_raw="/projects/proj-5000_pandemic_abm-1128.4.1438/"$name"_"$now"/raw/"
SRC_process="/data/gpfs/projects/punim1497/abm/results/"$name"/"
CID_process="/projects/proj-5000_pandemic_abm-1128.4.1438/"$name"_"$now"/process/"

MF_CFG="$HOME/.Arcitecta/mflux.cfg" # MediaFlux CLI config
NB_WORKERS=4

# --- Pre-checks ---
if ! command -v module >/dev/null 2>&1; then
  echo "Error: 'module' command not found (Lmod/Environment Modules not loaded?)." >&2
  exit 1
fi

module load unimelb-mf-clients

if ! command -v unimelb-mf-upload >/dev/null 2>&1; then
  echo "Error: 'unimelb-mf-upload' not available after loading module." >&2
  exit 1
fi

if [[ ! -d "$SRC_raw" ]]; then
  echo "Error: source path does not exist or is not a directory: $SRC_raw" >&2
  exit 1
fi
if [[ ! -d "$SRC_process" ]]; then
  echo "Error: source path does not exist or is not a directory: $SRC_process" >&2
  exit 1
fi

if [[ ! -f "$MF_CFG" ]]; then
  echo "Error: MediaFlux config not found: $MF_CFG" >&2
  exit 1
fi

echo Uploading $SRC_process
echo Destination $CID_process
unimelb-mf-upload --mf.config $MF_CFG --create-parents --nb-workers $NB_WORKERS --dest $CID_process $SRC_process

echo Uploading $SRC_raw
echo Destination $CID_raw
unimelb-mf-upload --mf.config $MF_CFG --create-parents --nb-workers $NB_WORKERS --dest $CID_raw $SRC_raw

echo "Upload complete!"
date '+%A %W %Y %X'