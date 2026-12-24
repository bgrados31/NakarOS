"""Lets the original theme test (tests/launcher/qa_texts.py) inspect `nakar watcher texts`."""
import os, sys

if os.path.basename(os.path.dirname(os.path.abspath(__file__))) == "only":   # without the Store there was no translator
    os.environ["VALORANT_STORE_TRANSLATE"] = "off"
sys.stdout.flush()
os.execv(os.environ["NAKAR_BIN"], ["nakar", "watcher", "texts", "valorant-"])
