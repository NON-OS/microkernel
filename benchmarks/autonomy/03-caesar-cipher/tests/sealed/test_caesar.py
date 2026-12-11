from caesar import encrypt, decrypt


def test_encrypt_basic():
    assert encrypt("abc", 1) == "bcd"
    assert encrypt("Hello, World!", 3) == "Khoor, Zruog!"


def test_wraps_around():
    assert encrypt("xyz", 3) == "abc"
    assert encrypt("XYZ", 3) == "ABC"


def test_negative_and_large_shift():
    assert encrypt("abc", -1) == "zab"
    assert encrypt("abc", 27) == "bcd"
    assert encrypt("abc", 26) == "abc"


def test_non_letters_unchanged():
    assert encrypt("123 !? \u00e9", 5) == "123 !? \u00e9"


def test_decrypt_round_trip():
    msg = "The Quick Brown Fox, 2024."
    for shift in (0, 1, 13, 25, -7, 100):
        assert decrypt(encrypt(msg, shift), shift) == msg
    assert decrypt("Khoor", 3) == "Hello"
