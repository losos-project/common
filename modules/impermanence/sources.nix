# The persisted directories' sources, created by numeric uid and gid before
# impermanence's own activation step looks for them.
#
# impermanence creates a missing source with `chown "$user:$group"`, by
# name. Inside an install's chroot activation, on a system whose users are
# made by a unit at boot (userborn, systemd-sysusers), there is no passwd
# file yet and even `chown root:root` fails, so every persisted directory
# printed a warning and the snippet was marked failed. With the sources
# already there, impermanence has nothing to create; what it still does,
# copying owner and mode from source to target by reference, needs no name.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.impermanence;
  declared = config.environment.persistence ? ${cfg.path};
  persist = config.environment.persistence.${cfg.path};

  # A missing fixed id is a configuration error, not something to skip.
  idOf =
    kind: set: idName: name:
    let
      found = set.${name} or null;
    in
    if found == null || found.${idName} == null then
      throw "losos.common.impermanence: persisted directory ${kind} '${name}' has no fixed ${idName}"
    else
      found.${idName};
  uidOf = idOf "owner" config.users.users "uid";
  gidOf = idOf "group" config.users.groups "gid";

  # Every proper ancestor of an absolute path, outermost first.
  ancestors =
    path:
    let
      parts = lib.filter (p: p != "") (lib.splitString "/" path);
    in
    lib.genList (n: "/" + lib.concatStringsSep "/" (lib.take (n + 1) parts)) (lib.length parts - 1);

  # A user's home among the ancestors is made as that user's, with its
  # homeMode, so the copy on the volume is never world-listable.
  homes = lib.listToAttrs (
    map (u: lib.nameValuePair u.home u) (
      lib.filter (u: u.isNormalUser && u.home != "/var/empty") (lib.attrValues config.users.users)
    )
  );
  parentSpec =
    path:
    if homes ? ${path} then
      {
        inherit path;
        uid = homes.${path}.uid;
        gid = gidOf homes.${path}.group;
        mode = homes.${path}.homeMode;
      }
    else
      {
        inherit path;
        uid = 0;
        gid = 0;
        mode = "0755";
      };
  leafSpec = d: {
    path = d.directory;
    uid = uidOf d.user;
    gid = gidOf d.group;
    inherit (d) mode;
  };

  # Parents first, then leaves: `install -d` needs the parent to exist.
  specs = lib.unique (
    lib.concatMap (d: map parentSpec (ancestors d.directory)) persist.directories
    ++ map leafSpec persist.directories
  );

  ensureLine =
    s:
    "ensure ${lib.escapeShellArg "${cfg.path}${s.path}"} ${toString s.uid} ${toString s.gid} ${s.mode}";
in
{
  # Only while the path is still declared: a system that forces
  # environment.persistence to { } (a disk image with a persistent root)
  # has no createPersistentStorageDirs to order against.
  config = lib.mkIf (cfg.enable && cfg.createSourcesByNumber && declared) {
    system.activationScripts = {
      persistentSourcesByNumber = {
        deps = [ ];
        text = ''
          ensure() {
            # path uid gid mode; only creates, never changes what exists.
            if [ ! -d "$1" ]; then
              ${pkgs.coreutils}/bin/install -d -m "$4" -o "$2" -g "$3" "$1"
            fi
          }
          ${lib.concatMapStringsSep "\n" ensureLine specs}
        '';
      };
      createPersistentStorageDirs.deps = [ "persistentSourcesByNumber" ];
    };
  };
}
