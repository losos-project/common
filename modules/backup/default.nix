# Restic backups to an S3 bucket and restoring them, under
# losos.common.backup: two scripts a system runs as its own jobs (LosOS
# starts each as a transient unit from its daemon, outside the daemon's
# sandbox, so the copy can read what the daemon must not).
#
# The bucket's settings are a credential the job is given with
# LoadCredentialEncrypted=: `NAME=value` lines (crates/backup's
# Bucket::env_file), of which the scripts export only the names they know.
# The repository password is RESTIC_PASSWORD_FILE, set by whoever starts
# the job. Neither is ever an argument, so neither is in `ps` or the
# journal. restic encrypts everything on the machine before it leaves.
#
# What is copied and how it goes back is the system's: paths, excludes and
# shell hooks for dumping databases into a staging folder, opening and
# closing an encrypted folder, stopping services and putting the staged
# files back.
{
  key = "losos-common-backup";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./options-hooks.nix
    ./scripts.nix
  ];
}
