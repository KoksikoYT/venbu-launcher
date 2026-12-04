"""Venbu private profile snapshot API, Python 3.12, SQLite, WSGI.

Only portable settings are accepted. Run behind an HTTPS reverse proxy;
the built-in development listener binds to loopback only.
"""
import argparse
import hashlib
import json
import os
import re
import secrets
import sqlite3
import time
from pathlib import Path
from wsgiref.simple_server import make_server

MAX_BODY = 16_384
MAX_SNAPSHOTS = 50
REQUIRED = {"schema", "mc", "loader", "ram", "smart_ram", "zgc", "profile",
            "apply_profile_on_launch", "theme"}
OPTIONAL = {"theme_accent", "theme_background"}
LOADERS = {"vanilla", "fabric", "quilt", "forge", "neoforge"}

def digest(token):
    return hashlib.sha256(token.encode("ascii")).hexdigest()

def validate(profile):
    if type(profile) is not dict or not REQUIRED <= profile.keys() or profile.keys() - REQUIRED - OPTIONAL:
        return False
    if type(profile["schema"]) is not int or profile["schema"] != 1:
        return False
    mc = profile["mc"]
    if type(mc) is not str or not re.fullmatch(r"[a-zA-Z0-9._+\-]{1,80}", mc) or mc in {".", ".."}:
        return False
    if type(profile["loader"]) is not str or profile["loader"] not in LOADERS:
        return False
    for name, low, high in (("ram", 2, 16), ("profile", 0, 3), ("theme", 0, 4)):
        if type(profile[name]) is not int or not low <= profile[name] <= high:
            return False
    for name in ("smart_ram", "zgc", "apply_profile_on_launch"):
        if type(profile[name]) is not bool:
            return False
    for name in OPTIONAL & profile.keys():
        color = profile[name]
        if type(color) is not list or len(color) != 3 or any(type(c) is not int or not 0 <= c <= 255 for c in color):
            return False
    return True

def connect(path):
    db = sqlite3.connect(path, timeout=5)
    db.execute("PRAGMA foreign_keys=ON")
    return db

def init(path):
    with connect(path) as db:
        db.executescript("""
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY,
            label TEXT NOT NULL UNIQUE,
            token_hash TEXT NOT NULL UNIQUE
        );
        CREATE TABLE IF NOT EXISTS snapshots (
            id INTEGER PRIMARY KEY,
            user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            created INTEGER NOT NULL,
            profile TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS snapshot_owner ON snapshots(user_id,id DESC);
        """)

def provision(path, label):
    if not re.fullmatch(r"[a-zA-Z0-9_-]{1,64}", label):
        raise ValueError("Invalid account label")
    token = secrets.token_urlsafe(48)
    with connect(path) as db:
        db.execute("INSERT INTO users(label,token_hash) VALUES(?,?) "
                   "ON CONFLICT(label) DO UPDATE SET token_hash=excluded.token_hash",
                   (label, digest(token)))
    return token

def revoke(path, label):
    with connect(path) as db:
        db.execute("DELETE FROM users WHERE label=?", (label,))

def app_factory(path):
    def respond(start, status, payload):
        data = json.dumps(payload, ensure_ascii=True, separators=(",", ":")).encode("utf-8")
        start(status, [("Content-Type","application/json"),("Content-Length",str(len(data))),
                       ("Cache-Control","no-store"),("X-Content-Type-Options","nosniff")])
        return [data]

    def app(env, start):
        route = env.get("PATH_INFO", "")
        method = env.get("REQUEST_METHOD", "")
        if route != "/v1/profiles":
            return respond(start,"404 Not Found",{"error":"not_found"})
        auth = env.get("HTTP_AUTHORIZATION", "")
        if not re.fullmatch(r"Bearer [A-Za-z0-9_-]{32,256}", auth):
            return respond(start,"401 Unauthorized",{"error":"unauthorized"})
        try:
            with connect(path) as db:
                row = db.execute("SELECT id FROM users WHERE token_hash=?", (digest(auth[7:]),)).fetchone()
                if not row:
                    return respond(start,"401 Unauthorized",{"error":"unauthorized"})
                user = row[0]
                if method == "GET":
                    row = db.execute("SELECT profile FROM snapshots WHERE user_id=? ORDER BY id DESC LIMIT 1",(user,)).fetchone()
                    if not row:
                        return respond(start,"404 Not Found",{"error":"no_snapshot"})
                    return respond(start,"200 OK",json.loads(row[0]))
                if method != "POST":
                    return respond(start,"405 Method Not Allowed",{"error":"method"})
                if env.get("CONTENT_TYPE","").split(";")[0].strip().lower() != "application/json":
                    return respond(start,"415 Unsupported Media Type",{"error":"content_type"})
                try:
                    length=int(env.get("CONTENT_LENGTH",""))
                except (TypeError,ValueError):
                    return respond(start,"411 Length Required",{"error":"length"})
                if not 0 < length <= MAX_BODY:
                    return respond(start,"413 Content Too Large",{"error":"length"})
                try:
                    raw=env["wsgi.input"].read(length)
                    if len(raw)!=length:
                        raise ValueError("incomplete body")
                    profile=json.loads(raw)
                except (ValueError,UnicodeError,RecursionError):
                    return respond(start,"400 Bad Request",{"error":"json"})
                if not validate(profile):
                    return respond(start,"400 Bad Request",{"error":"profile"})
                payload=json.dumps(profile,separators=(",",":"),ensure_ascii=True)
                db.execute("BEGIN IMMEDIATE")
                latest=db.execute("SELECT id,profile FROM snapshots WHERE user_id=? ORDER BY id DESC LIMIT 1",(user,)).fetchone()
                if latest and json.loads(latest[1])==profile:
                    return respond(start,"200 OK",{"id":latest[0],"unchanged":True})
                count=db.execute("SELECT count(*) FROM snapshots WHERE user_id=?",(user,)).fetchone()[0]
                if count>=MAX_SNAPSHOTS:
                    return respond(start,"409 Conflict",{"error":"snapshot_quota"})
                cur=db.execute("INSERT INTO snapshots(user_id,created,profile) VALUES(?,?,?)",(user,int(time.time()),payload))
                db.commit()
                return respond(start,"201 Created",{"id":cur.lastrowid})
        except (sqlite3.Error, OSError):
            return respond(start,"503 Service Unavailable",{"error":"storage_unavailable"})
    return app

def main():
    os.umask(0o077)
    parser=argparse.ArgumentParser()
    parser.add_argument("--db", default=os.environ.get("VENBU_CLOUD_DB","venbu-cloud.sqlite3"))
    sub=parser.add_subparsers(dest="action",required=True)
    for name in ("provision","revoke"):
        sub.add_parser(name).add_argument("label")
    sub.add_parser("serve").add_argument("--port",type=int,default=8765)
    args=parser.parse_args()
    path=Path(args.db)
    init(path)
    if args.action=="provision":
        print(provision(path,args.label))
    elif args.action=="revoke":
        revoke(path,args.label)
    else:
        with make_server("127.0.0.1",args.port,app_factory(path)) as server:
            server.serve_forever()

if __name__=="__main__":
    main()
