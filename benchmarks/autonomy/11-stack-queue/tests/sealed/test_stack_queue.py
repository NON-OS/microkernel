import pytest

from stackqueue import EmptyError, Queue, Stack


def test_stack_lifo_order():
    s = Stack()
    for x in [1, 2, 3]:
        s.push(x)
    assert len(s) == 3
    assert s.peek() == 3
    assert s.pop() == 3
    assert s.pop() == 2
    assert len(s) == 1
    assert not s.is_empty()
    assert s.pop() == 1
    assert s.is_empty() is True


def test_queue_fifo_order():
    q = Queue()
    for x in "abc":
        q.enqueue(x)
    assert q.peek() == "a"
    assert q.dequeue() == "a"
    q.enqueue("d")
    assert [q.dequeue() for _ in range(3)] == ["b", "c", "d"]
    assert q.is_empty() is True
    assert len(q) == 0


def test_iteration_does_not_modify():
    s = Stack()
    q = Queue()
    for x in [1, 2, 3]:
        s.push(x)
        q.enqueue(x)
    assert list(s) == [3, 2, 1]
    assert list(q) == [1, 2, 3]
    assert len(s) == 3 and len(q) == 3


def test_empty_errors():
    s = Stack()
    q = Queue()
    assert issubclass(EmptyError, Exception)
    with pytest.raises(EmptyError):
        s.pop()
    with pytest.raises(EmptyError):
        s.peek()
    with pytest.raises(EmptyError):
        q.dequeue()
    with pytest.raises(EmptyError):
        q.peek()


def test_errors_after_draining():
    s = Stack()
    s.push(None)
    assert s.pop() is None
    with pytest.raises(EmptyError):
        s.pop()
    q = Queue()
    q.enqueue(0)
    assert q.dequeue() == 0
    with pytest.raises(EmptyError):
        q.dequeue()
