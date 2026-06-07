# shellwhy fixture: fish config
starship init fish | source
direnv hook fish | source
source ~/.asdf/asdf.fish
fnm env --use-on-cd | source

