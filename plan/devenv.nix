{ pkgs, ... }:

let
  fontPaths = pkgs.lib.concatMapStringsSep " " (font: "--font-path ${font}/share/fonts") [
    pkgs.fraunces
    pkgs.nunito
    pkgs.noto-fonts-color-emoji
  ];
  typst = "${pkgs.typst}/bin/typst";
in
{
  packages = [ pkgs.typst ];

  # roadmap.typ -> roadmap.pdf
  scripts.build.exec = ''
    cd "$DEVENV_ROOT"
    ${typst} compile --ignore-system-fonts ${fontPaths} roadmap.typ roadmap.pdf
  '';

  # Builds again after every save.
  scripts.watch.exec = ''
    cd "$DEVENV_ROOT"
    ${typst} watch --ignore-system-fonts ${fontPaths} roadmap.typ roadmap.pdf
  '';
}
