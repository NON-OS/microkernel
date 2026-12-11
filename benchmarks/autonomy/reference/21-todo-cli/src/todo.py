import argparse
import json
import os
import sys


def load(path):
    if not os.path.exists(path):
        return {"next": 1, "tasks": []}
    with open(path) as f:
        return json.load(f)


def save(path, data):
    with open(path, "w") as f:
        json.dump(data, f)


def main(argv=None):
    p = argparse.ArgumentParser(prog="todo")
    p.add_argument("--db", required=True)
    sub = p.add_subparsers(dest="cmd", required=True)
    a = sub.add_parser("add")
    a.add_argument("text")
    sub.add_parser("list")
    d = sub.add_parser("done")
    d.add_argument("id", type=int)
    args = p.parse_args(argv)
    data = load(args.db)
    if args.cmd == "add":
        n = data["next"]
        data["tasks"].append({"id": n, "text": args.text, "done": False})
        data["next"] = n + 1
        save(args.db, data)
        print(f"added {n}")
    elif args.cmd == "list":
        if not data["tasks"]:
            print("no tasks")
        for t in data["tasks"]:
            print(f"{t['id']} [{'x' if t['done'] else ' '}] {t['text']}")
    else:
        for t in data["tasks"]:
            if t["id"] == args.id:
                t["done"] = True
                save(args.db, data)
                print(f"done {args.id}")
                return 0
        print(f"error: no task {args.id}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
