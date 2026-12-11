import heapq
import itertools


def _run(graph, source):
    if source not in graph.nodes():
        raise KeyError(source)
    dist = {source: 0}
    prev = {}
    counter = itertools.count()
    heap = [(0, next(counter), source)]
    done = set()
    while heap:
        d, _, u = heapq.heappop(heap)
        if u in done:
            continue
        done.add(u)
        for v, w in graph.neighbors(u).items():
            nd = d + w
            if v not in dist or nd < dist[v]:
                dist[v] = nd
                prev[v] = u
                heapq.heappush(heap, (nd, next(counter), v))
    return dist, prev


def distances(graph, source):
    return _run(graph, source)[0]


def shortest_path(graph, source, target):
    if target not in graph.nodes():
        raise KeyError(target)
    dist, prev = _run(graph, source)
    if target not in dist:
        return None
    path = [target]
    while path[-1] != source:
        path.append(prev[path[-1]])
    return dist[target], path[::-1]
