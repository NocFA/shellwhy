# shellwhy fixture: bash rc
eval "$(starship init bash)"
eval "$(direnv hook bash)"
export NVM_DIR="$HOME/.nvm"
[ -s "$NVM_DIR/nvm.sh" ] && . "$NVM_DIR/nvm.sh"

