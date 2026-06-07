# shellwhy fixture: zshrc
export ZSH="$HOME/.oh-my-zsh"
source "$ZSH/oh-my-zsh.sh"
source "$HOME/.zinit/bin/zinit.zsh"
eval "$(starship init zsh)"
eval "$(pyenv init -)"

