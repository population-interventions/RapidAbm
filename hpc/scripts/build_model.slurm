#!/bin/bash
#SBATCH --partition sapphire,cascade
#SBATCH --time 0:02:00 
#SBATCH --cpus-per-task=4
#SBATCH --job-name="Build"
#SBATCH --array=0

date '+%A %W %Y %X'
module load GCCcore/11.3.0
module load Rust/1.87.0
cd /data/gpfs/projects/$SLURM_JOB_ACCOUNT/abm/rapidAbm
cargo build --release --target-dir $scratch/build/$name
date '+%A %W %Y %X'