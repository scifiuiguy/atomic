# Quest QA (PinchTest)

Session reports and logcats from `install_and_save_logcat` are stored **in this game repo** (not in the shared Immersive_QA clone).

| Path | Contents |
| --- | --- |
| `QA/<yyyy-MM-dd>/QA-*.md` | Session reports |
| `QA/logs/<yyyy-MM-dd>/*-logcat*.txt` | Pulled logcats |
| `BUG-*.md` | Promoted bugs (`qa_close_session`) |
| `BUGS_*.md` | Generated index (`gen_bugs_md.py`) |

With this repo's `tools` on PATH:

```powershell
qa_close_session -Latest
```

Workflow: [Immersive_QA bugs/bugs_workflow.md](https://github.com/scifiuiguy/Immersive_QA/blob/main/bugs/bugs_workflow.md).
