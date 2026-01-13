
name=$(echo ${1:-MISSING_NAME_ARGUMENT})
now=$(date +"%Y-%m-%dT%H_%M_%S")

BASE_FOLDER='/data/gpfs/projects/punim1497/abm/rapidAbm/hpc/scripts'
scriptDir=/data/gpfs/projects/punim1497/abm/slurm_out/$name
mkdir -p $scriptDir/

cd $scriptDir
sbatch --export=name=$name,now=$now $BASE_FOLDER/upload_mediaflux.slurm
