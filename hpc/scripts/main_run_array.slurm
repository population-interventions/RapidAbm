#!/bin/bash
#SBATCH --partition cascade
#SBATCH -A punim1497
#SBATCH --time 0:02:00 
#SBATCH --cpus-per-task=1
#SBATCH --job-name="Array"

date '+%A %W %Y %X'
module load GCCcore/11.3.0
module load Rust/1.78.0
cd /data/gpfs/projects/punim1497/abm/rapidAbm
cargo run --release --target $scratch/$name/build $name ${SLURM_ARRAY_TASK_ID} $scratch
date '+%A %W %Y %X'

