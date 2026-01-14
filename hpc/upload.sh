PROJECT=$(readlink -f .)
PROJECT=${PROJECT/'/data/gpfs/projects/'/''}
PROJECT="${PROJECT%%/*}"

name=$(echo ${1:-MISSING_NAME_ARGUMENT})
now=$(date +"%Y-%m-%dT%H_%M_%S")

BASE_FOLDER=/data/gpfs/projects/$PROJECT/abm/rapidAbm/hpc/scripts
scriptDir=/data/gpfs/projects/$PROJECT/abm/slurm_out/$name
mkdir -p $scriptDir/

cd $scriptDir
sbatch --export=name=$name,now=$now --account=$PROJECT $BASE_FOLDER/upload_mediaflux.slurm
