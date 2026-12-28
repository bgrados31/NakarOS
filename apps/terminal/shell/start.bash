# What bash reads when it opens in the NakarOS terminal: first everything of the system and of the person, as always, and then what is ours. Whoever
# has their own prompt keeps it. NAKAR_PLAIN=1 leaves bash as it comes.
#  · suggestions while writing, colours in what is written and menus of possibilities (ble.sh, if it is there)
#  · a prompt that says where you are, the branch, and how the last one ended
#  · it tells the window when a command begins and ends (OSC 133)
[[ $- == *i* ]] || return 0
_nakar_first=$PS1
if [[ -z ${NAKAR_PLAIN-} && -z ${BLE_VERSION-} && -r ${NAKAR_BLESH-} ]]; then
    mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"
    source -- "$NAKAR_BLESH" --noattach --rcfile=/dev/null
    printf '\e[H\e[J'          # what it says the first time, while it prepares
fi
for _nakar_f in /etc/bashrc /etc/bash.bashrc; do [[ ! -r $_nakar_f ]] || source "$_nakar_f"; done
_nakar_system=$PS1
[[ ! -r ~/.bashrc ]] || source ~/.bashrc
unset _nakar_f
[[ -z ${NAKAR_PLAIN-} ]] || return 0

# ── how the last one ended and how long it took ──
_nakar_starts() {
    _nakar_from=${EPOCHREALTIME/[.,]/}
    local line=${1:-$(HISTTIMEFORMAT='' builtin history 1)}
    [[ -n ${1-} ]] || line=${line#*[0-9]  }
    line=${line//[[:cntrl:]]/ }
    printf '\e]133;C;%s\a' "${line:0:160}"
}
_nakar_ends() {
    local code=$? lasted=
    if [[ -n ${_nakar_from-} ]]; then
        lasted=$((${EPOCHREALTIME/[.,]/} - _nakar_from))
        printf '\e]133;D;%s\a' "$code"
    fi
    _nakar_from=
    printf '\e]133;A\a\e]7;%s\a' "$PWD"
    [[ -z $_nakar_ours ]] || _nakar_prompt "$code" "$lasted"
    return "$code"
}
# ── the prompt: with the sixteen colours of the theme, so it changes with it ──
_nakar_branch() {      # reads it from the folder .git: without starting any program
    local d=$PWD head
    until [[ -e $d/.git ]]; do [[ -n $d ]] || return 1; d=${d%/*}; done
    [[ -d $d/.git ]] && d=$d/.git || { read -r _ d <"$d/.git"; [[ $d == /* ]] || d=$PWD/$d; }
    read -r head <"$d/HEAD" 2>/dev/null || return 1
    [[ $head == ref:* ]] && REPLY=${head#ref: refs/heads/} || REPLY=${head:0:7}
}
_nakar_left=$'\uE0B6' _nakar_right=$'\uE0B4' _nakar_fork=$'\uE725'
_nakar_prompt() {
    local code=$1 lasted=$2 place=${PWD/#"$HOME"/\~} line right= REPLY
    [[ ${#place} -le 48 ]] || place="…/${place##*/}"
    # a pill with the place, and next to it the branch, with a dot if there is something to save
    line='\[\e[30m\]'$_nakar_left'\[\e[40;97;1m\] '"${place//\\/\\\\}"' \[\e[0;30m\]'$_nakar_right'\[\e[0m\]'
    if _nakar_branch; then
        line+='  \[\e[35m\]'$_nakar_fork' '"${REPLY//\\/\\\\}"'\[\e[0m\]'
        [[ -z $(timeout .15 git --no-optional-locks status --porcelain -uno 2>/dev/null | head -c1) ]] || line+=' \[\e[33m\]●\[\e[0m\]'
    fi
    [[ -z ${IN_NIX_SHELL-} ]] || line+='  \[\e[34m\]nix\[\e[0m\]'
    [[ -z ${VIRTUAL_ENV-} ]] || line+='  \[\e[34m\]'"${VIRTUAL_ENV##*/}"'\[\e[0m\]'
    if [[ ${lasted:-0} -ge 2000000 ]]; then
        local s=$((lasted / 1000000))
        ((s < 60)) && right="$s s" || { ((s < 3600)) && right="$((s / 60)) min $((s % 60)) s" || right="$((s / 3600)) h $((s / 60 % 60)) min"; }
        right='\[\e[90m\]'"$right"'\[\e[0m\]'
    fi
    ((code == 0 || code == 130)) || right+="${right:+  }"'\[\e[31m\]✘ '"$code"'\[\e[0m\]'
    [[ -z $right ]] || line+="  $right"
    local ink=36; ((code == 0 || code == 130)) || ink=31; ((EUID)) || ink=31
    PS1=$'\n'"$line"$'\n''\[\e['"$ink"';1m\]❯\[\e[0m\] '
}
_nakar_ours=; [[ $PS1 != "$_nakar_system" || ${PROMPT_COMMAND[*]-} == *starship* ]] || _nakar_ours=1
PS2='\[\e[90m\]·\[\e[0m\] '
unset _nakar_first _nakar_system
if [[ ${BLE_VERSION-} && ! ${_ble_attached-} ]]; then
    blehook PREEXEC!=_nakar_starts
    bleopt edit_abell= edit_vbell= 2>/dev/null
    bleopt exec_errexit_mark= exec_elapsed_mark= exec_exit_mark= prompt_eol_mark=$'\e[90m⏎\e[0m' history_share=1
    # The ones above are left with only what was written
    [[ -z $_nakar_ours ]] || bleopt prompt_ps1_final=$'\n''\[\e[36;1m\]❯\[\e[0m\] '
    # suggestions, quiet; what is written, with the colours of the theme
    ble-face auto_complete=fg=8 region=reverse region_insert=fg=8 syntax_error=fg=1 syntax_default=none command_builtin=fg=6 command_builtin_dot=fg=6 \
        command_function=fg=6 command_alias=fg=6 command_file=fg=6 command_keyword=fg=5 command_directory=fg=4,underline command_jobs=fg=6 \
        filename_directory=fg=4 filename_directory_sticky=fg=4 filename_executable=fg=2 filename_other=none filename_warning=fg=1 filename_link=fg=6 filename_orphan=fg=1 \
        syntax_quoted=fg=2 syntax_quotation=fg=2 syntax_escape=fg=5 syntax_varname=fg=3 syntax_param_expansion=fg=3 syntax_delimiter=fg=7 syntax_glob=fg=5 \
        syntax_comment=fg=8 syntax_expr=fg=4 syntax_history_expansion=fg=5 syntax_function_name=fg=6,bold argument_option=fg=7 argument_error=fg=1 \
        varname_unset=fg=3 varname_empty=fg=3 varname_number=fg=3 varname_export=fg=3 varname_array=fg=3 varname_hash=fg=3 varname_readonly=fg=3 varname_transform=fg=3 varname_expr=fg=3 \
        menu_filter_fixed=bold menu_filter_input=bold,fg=6 menu_desc_type=fg=8 menu_desc_default=fg=8 2>/dev/null
    PROMPT_COMMAND=(_nakar_ends ${PROMPT_COMMAND[@]+"${PROMPT_COMMAND[@]}"})
    [[ -z ${NAKAR_HELLO-} ]] || { unset NAKAR_HELLO; "${NAKAR_BIN:-nakar}" hello; }
    ble-attach
else
    ((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] < 503)) || PS0='${ _nakar_starts; }'${PS0-}      # inside this same shell: it keeps the time
    PROMPT_COMMAND=(_nakar_ends ${PROMPT_COMMAND[@]+"${PROMPT_COMMAND[@]}"})
    [[ -z ${NAKAR_HELLO-} ]] || { unset NAKAR_HELLO; "${NAKAR_BIN:-nakar}" hello; }
fi
alias ls='ls --color=auto --group-directories-first' grep='grep --color=auto'
