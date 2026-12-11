def _fmt(cents):
    return "%d.%02d" % (cents // 100, cents % 100)


def balance_report(ledger):
    accts = ledger.accounts()
    lines = ["%s %s" % (n, _fmt(accts[n])) for n in sorted(accts)]
    lines.append("TOTAL " + _fmt(sum(accts.values())))
    return "\n".join(lines)
