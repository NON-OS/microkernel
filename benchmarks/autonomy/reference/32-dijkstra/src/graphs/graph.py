class Graph:
    def __init__(self):
        self._adj = {}

    def add_edge(self, u, v, weight):
        if weight < 0:
            raise ValueError("negative weight")
        self._adj.setdefault(u, {})
        self._adj.setdefault(v, {})
        old = self._adj[u].get(v)
        if old is None or weight < old:
            self._adj[u][v] = weight

    def nodes(self):
        return set(self._adj)

    def neighbors(self, u):
        return dict(self._adj[u])
