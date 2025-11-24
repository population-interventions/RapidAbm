#!/bin/bash
#SBATCH --partition sapphire,cascade
#SBATCH -A punim1497
#SBATCH --time 0:02:00 
#SBATCH --cpus-per-task=1
#SBATCH --job-name="Array"

#module load GCCcore/11.3.0
#module load Rust/1.87.0
#cd /data/gpfs/projects/punim1497/abm/rapidAbm
#cargo run --release --target-dir $scratch/$name/build $name ${SLURM_ARRAY_TASK_ID} $scratch/$name/output

date '+%A %W %Y %X'
(
  cd /data/gpfs/projects/punim1497/abm/rapidAbm || exit
  $scratch/build/$name/release/rapid_abm $name ${SLURM_ARRAY_TASK_ID} $scratch/$name/output
)
date '+%A %W %Y %X'

