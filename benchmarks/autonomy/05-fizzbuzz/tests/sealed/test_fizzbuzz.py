import pytest
from fizzbuzz import fizzbuzz


def test_first_five():
    assert fizzbuzz(5) == ["1", "2", "Fizz", "4", "Buzz"]


def test_fifteen():
    out = fizzbuzz(15)
    assert len(out) == 15
    assert out[14] == "FizzBuzz"
    assert out[9] == "Buzz"
    assert out[5] == "Fizz"
    assert out[6] == "7"


def test_zero_is_empty():
    assert fizzbuzz(0) == []


def test_all_strings_and_length():
    out = fizzbuzz(100)
    assert len(out) == 100
    assert all(isinstance(x, str) for x in out)
    assert out.count("FizzBuzz") == 6
    assert out.count("Fizz") == 27
    assert out.count("Buzz") == 14


def test_negative_raises():
    with pytest.raises(ValueError):
        fizzbuzz(-1)
