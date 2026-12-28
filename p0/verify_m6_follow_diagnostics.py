"""Strict verifier for M6 synthetic stage-count trace; never prints unchecked guest text."""
import re

STAGES = frozenset((
    "setup","auth_member","auth_host_marker","records","follow_entry","create_open",
    "create_due_input","create_reason_input","create_save","create_due_open","create_reason_visible",
    "postpone_open","postpone_due_input","postpone_reason_input","postpone_save","postpone_due_open",
    "postpone_original","postpone_reason_visible","dismiss_open","dismiss_reason_input","dismiss_save",
    "dismissed_due","reopen_open","reopen_reason_input","reopen_save","reopen_due_open",
    "reopen_reason_visible","dismiss_reason_visible","no_direct_complete","back_to_list","reopen_detail",
    "history_postpone_visible","final_proof"
))
COUNTS = frozenset((
    "active_a","active_b","locked_a_unlock","locked_a_create","title","entry_enabled","loading",
    "save_any","save_enabled","reload_enabled","cancel_enabled","back_enabled","create_enabled","history",
    "due_input","reason_input","change_reason_input","no_records","expected_open","expected_dismissed",
    "expected_reason","expected_list_row","error.input.invalid","error.record.stateConflict",
    "error.record.revisionConflict","error.record.linkLost","error.operation.conflict",
    "error.session.locked","error.storage.failed","error.app.unexpected"
))
READBACK = frozenset(("not_attempted","unavailable","not_observed","ambiguous","row_only","row_and_revision"))

def validated_lines(raw, proof):
    # The proof is a random host-generated synthetic run identifier, not user/member identity.
    if not isinstance(raw,str) or not re.fullmatch(r"[0-9a-f]{32}",proof) or len(raw)>32768:
        raise ValueError("invalid diagnostic envelope")
    lines=raw.replace("\r\n","\n").splitlines()
    if not lines or lines[0]!="m6diag.v1 "+proof or len(lines)>128:
        raise ValueError("diagnostic missing or belongs to another run")
    result=[]
    for line in lines[1:]:
        key,sep,value=line.partition("=")
        if sep!="=": raise ValueError("invalid diagnostic record")
        if key in ("stage","pass","failed"):
            ok=value in STAGES
        elif key.startswith("count."):
            ok=key[6:] in COUNTS and re.fullmatch(r"-1|0|[1-9][0-9]{0,2}",value) is not None
        elif key=="readback":
            ok=value in READBACK
        else:
            ok=False
        if not ok: raise ValueError("unapproved diagnostic record")
        result.append(line)
    return result

def report(v,pkg,proof):
    """Read only this run's synthetic files. Diagnostics cannot confer test success."""
    try:
        raw=v.adb("shell","run-as",pkg,"cat","cache/m6-follow-diag-"+proof+".txt")
        lines=validated_lines(raw,proof)
    except Exception:
        print("M6_FOLLOW_DIAG missing_or_invalid")
    else:
        for line in lines:
            print("M6_FOLLOW_DIAG "+line)
    try:
        # Do not print a proof value or reuse an earlier marker.
        matching=v.adb("shell","run-as",pkg,"cat","cache/m6-follow-proof")==proof
    except Exception:
        matching=False
    print("M6_FOLLOW_DIAG current_final_proof="+("yes" if matching else "no"))
