def flatten(items):
    if not isinstance(items, list):
        raise TypeError("flatten expects a list")
    out = []
    stack = [iter(items)]
    while stack:
        for x in stack[-1]:
            if isinstance(x, list):
                stack.append(iter(x))
                break
            out.append(x)
        else:
            stack.pop()
    return out
