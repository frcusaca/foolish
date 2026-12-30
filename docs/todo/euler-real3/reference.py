"""Python reference answers for the Euler problems solved in Foolish here (independent, naive where cheap)."""
from math import factorial, isqrt

def p1(n=1000): return sum(i for i in range(n) if i % 3 == 0 or i % 5 == 0)
def p2(n=4_000_000):
    a, b, s = 1, 2, 0
    while b <= n:
        if b % 2 == 0: s += b
        a, b = b, a + b
    return s
def p3(m=600851475143):
    f = 2
    while f * f <= m:
        if m % f == 0: m //= f
        else: f += 1
    return m
def p4(lo=100, hi=999):
    return max(a * b for a in range(lo, hi + 1) for b in range(a, hi + 1) if str(a * b) == str(a * b)[::-1])
def p5(n=20):
    from math import lcm
    r = 1
    for i in range(1, n + 1): r = lcm(r, i)
    return r
def p6(n=100): return sum(range(1, n + 1)) ** 2 - sum(i * i for i in range(1, n + 1))
def p7(n=10001):
    c, k = 1, 0
    while k < n:
        c += 1
        if c > 1 and all(c % d for d in range(2, isqrt(c) + 1)): k += 1
    return c
def p9(s=1000):
    for a in range(1, s):
        for b in range(a, s):
            c = s - a - b
            if c > b and a * a + b * b == c * c: return a * b * c
def p10(n=2_000_000):
    sv = bytearray([1]) * n; sv[0:2] = b"\0\0"
    for i in range(2, isqrt(n) + 1):
        if sv[i]: sv[i*i::i] = bytearray(len(sv[i*i::i]))
    return sum(i for i in range(n) if sv[i])
def ndiv(t): return sum(2 if d * d != t else 1 for d in range(1, isqrt(t) + 1) if t % d == 0)
def p12(k=500):
    i, t = 1, 1
    while ndiv(t) <= k: i += 1; t += i
    return t
def clen(n):
    l = 1
    while n != 1: n = n // 2 if n % 2 == 0 else 3 * n + 1; l += 1
    return l
def p14(n=1_000_000): return max(range(1, n), key=lambda s: (clen(s), -s))
def p15(n=20): return factorial(2 * n) // factorial(n) ** 2
def p16(e=1000): return sum(map(int, str(2 ** e)))
def p19():
    import datetime
    return sum(1 for y in range(1901, 2001) for m in range(1, 13) if datetime.date(y, m, 1).weekday() == 6)
def p20(n=100): return sum(map(int, str(factorial(n))))
def d(n): return sum(i + (n // i if n // i != i else 0) for i in range(2, isqrt(n) + 1) if n % i == 0) + 1 if n > 1 else 0
def p21(n=10000): return sum(a for a in range(2, n) if d(a) != a and d(d(a)) == a)
def p25(digits=1000):
    a, b, i = 1, 1, 2
    while len(str(b)) < digits: a, b, i = b, a + b, i + 1
    return i

if __name__ == "__main__":
    import sys
    for name, fn in [("1", p1), ("2", p2), ("3", p3), ("4", p4), ("5", p5), ("6", p6), ("7", p7), ("9", p9),
                     ("10", p10), ("12", p12), ("14", p14), ("15", p15), ("16", p16), ("19", p19), ("20", p20),
                     ("21", p21), ("25", p25)]:
        print(name, fn())
