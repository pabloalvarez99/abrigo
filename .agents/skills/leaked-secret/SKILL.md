---
name: leaked-secret
description: A key, token, password or data that may not be published reached a commit, a log or an artifact. Use before trying to remove it.
---

# A secret was pushed

## In this order

1. **Revoke it and issue a new one.** Now, before touching git.
2. **Take it as read.** Look at what it could do and at the logs of its use.
3. **Only then clean up:** the file, the history, the job logs and artifacts.
4. Say what happened, without repeating the secret.

## Do not promise it is gone

A force push does not delete it. The old commit can still be reached by its
SHA, and copies live in forks, clones, pull request references, caches and job
logs. Asking the host to purge helps; it does not recall what was copied.

## When there is nothing to revoke

Personal data or measurements you may not publish cannot be rotated. Assume
copies exist and tell whoever owns them. A history rewrite in the same
repository can leave the old commits reachable: publishing the clean history in
a new repository, with the old one made private, avoids that. Old local clones
must not push again.
