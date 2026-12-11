import pytest

from adventure.world import World
from adventure.game import Game

WORLD = {
    "hall": {"items": ["lamp", "key"], "exits": {"north": "library", "east": {"to": "vault", "needs": "key"}}},
    "library": {"items": ["book"], "exits": {"south": "hall"}},
    "vault": {"exits": {"west": "hall", "down": "exit"}},
    "exit": {"end": True},
}


def new_game():
    return Game(World.from_dict(WORLD), "hall")


def test_look_and_move():
    g = new_game()
    assert g.handle("look") == "hall: exits east, north; items key, lamp"
    assert g.handle("go north") == "You enter library."
    assert g.room == "library"
    assert g.handle("go west") == "You can't go that way."
    assert g.handle("  GO   South ") == "You enter hall."
    assert g.handle("dance") == "Unknown command."


def test_items():
    g = new_game()
    assert g.handle("inventory") == "You carry nothing."
    assert g.handle("take lamp") == "Taken lamp."
    assert g.handle("take lamp") == "No lamp here."
    assert g.handle("take key") == "Taken key."
    assert g.inventory == ["key", "lamp"]
    assert g.handle("inventory") == "You carry: key, lamp"
    assert g.handle("look") == "hall: exits east, north; items none"
    assert g.handle("drop sword") == "You don't have sword."
    assert g.handle("go north") == "You enter library."
    assert g.handle("drop lamp") == "Dropped lamp."
    assert g.handle("look") == "library: exits south; items book, lamp"


def test_locked_exit():
    g = new_game()
    assert g.handle("go east") == "The way is locked."
    assert g.room == "hall"
    g.handle("take key")
    assert g.handle("go east") == "You enter vault."
    assert g.handle("look") == "vault: exits down, west; items none"


def test_end_room():
    g = new_game()
    for cmd in ["take key", "go east"]:
        g.handle(cmd)
    assert not g.over
    assert g.handle("go down") == "You enter exit."
    assert g.over
    assert g.handle("look") == "Game over."
    assert g.handle("go up") == "Game over."


def test_world_validation():
    with pytest.raises(ValueError):
        World.from_dict({"a": {"exits": {"n": "b"}}})
    with pytest.raises(ValueError):
        World.from_dict({"a": {"exits": {"n": {"to": "nowhere", "needs": "x"}}}})
    w = World.from_dict({"solo": {}})
    g = Game(w, "solo")
    assert g.handle("look") == "solo: exits none; items none"
