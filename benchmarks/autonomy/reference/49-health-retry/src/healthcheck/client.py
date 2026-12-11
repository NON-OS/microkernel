import time
import urllib.error
import urllib.request

_opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def probe(base_url):
    try:
        with _opener.open(base_url.rstrip("/") + "/health", timeout=5) as r:
            r.read()
            return r.status
    except urllib.error.HTTPError as e:
        e.read()
        return e.code
    except OSError:
        return None


def check_health(base_url, retries=0, delay=0.0):
    attempts = retries + 1
    for i in range(attempts):
        if probe(base_url) == 200:
            return True
        if i < attempts - 1:
            time.sleep(delay)
    return False
