{
  description = "An LLM powered linter for rules which cannot be specified by conventional means";

  inputs = {
    nixpkgs.url = "nixpkgs";
    treefmt-nix.url = "github:numtide/treefmt-nix";
  };

  outputs =
    {
      self,
      nixpkgs,
      treefmt-nix,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      treefmtEval = treefmt-nix.lib.evalModule pkgs ./treefmt.nix;
    in
    {
      formatter.${system} = treefmtEval.config.build.wrapper;

      checks.${system} = treefmtEval.config.build.check self;

      devShells.${system}.default =
        with pkgs;
        mkShell {
          name = "qualm-default";

          packages = [
            rustc
            cargo
            clippy
          ];
        };
    };
}
