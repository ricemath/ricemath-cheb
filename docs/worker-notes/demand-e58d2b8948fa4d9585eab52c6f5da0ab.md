Plan: fix task/plan-row wording in spec/remez.yaml and related pages; add tools/check_user_text.py + gate step; run only its self-test.
step1: fixed spec/remez.yaml line 18; next write tools/check_user_text.py
step2: wrote tools/check_user_text.py (self-test ok, repo check ok), added gate step; next: verify gate step lines run, commit
last: committed 6ccf623e; checks pass; full gate not run (session rule). Stopping.
