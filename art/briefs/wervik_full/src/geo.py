"""Geodesy helpers (numpy only): WGS84 <-> local metric frame, WGS84 <-> Belgian Lambert 72 (EPSG:31370).

Local frame: x east, y north, metres, a tangent-plane approximation around (LAT0, LON0) (the Wervik town hall).
Over 4 km the scale error is below 0.05 %, well under the precision of the data.
"""
import math

import numpy as np

LAT0, LON0 = 50.77797, 3.04354          # Stadhuis Wervik (OSM way 187409941 centroid), local origin


def m_per_deg(lat):
    p = math.radians(lat)
    mlat = 111132.954 - 559.822 * math.cos(2 * p) + 1.175 * math.cos(4 * p)
    mlon = 111412.84 * math.cos(p) - 93.5 * math.cos(3 * p) + 0.118 * math.cos(5 * p)
    return mlat, mlon


MLAT, MLON = m_per_deg(LAT0)


def ll_to_xy(lat, lon):
    lat = np.asarray(lat, float)
    lon = np.asarray(lon, float)
    return (lon - LON0) * MLON, (lat - LAT0) * MLAT


def xy_to_ll(x, y):
    x = np.asarray(x, float)
    y = np.asarray(y, float)
    return LAT0 + y / MLAT, LON0 + x / MLON


# ---------------------------------------------------------------- Lambert 72 (EPSG:31370)
WGS84 = (6378137.0, 1 / 298.257223563)
INTL = (6378388.0, 1 / 297.0)
# BD72 -> WGS84, position vector (EPSG:15929 / proj towgs84 used by EPSG:31370)
TOWGS84 = (-106.8686, 52.2978, -103.7239, 0.3366, -0.457, 1.8422, -1.2747)


def _geo_to_ecef(lat, lon, h, ell):
    a, f = ell
    e2 = f * (2 - f)
    lat, lon = np.radians(lat), np.radians(lon)
    n = a / np.sqrt(1 - e2 * np.sin(lat) ** 2)
    return np.array([(n + h) * np.cos(lat) * np.cos(lon), (n + h) * np.cos(lat) * np.sin(lon),
                     (n * (1 - e2) + h) * np.sin(lat)])


def _ecef_to_geo(X, ell):
    a, f = ell
    e2 = f * (2 - f)
    x, y, z = X
    lon = np.arctan2(y, x)
    p = np.hypot(x, y)
    lat = np.arctan2(z, p * (1 - e2))
    for _ in range(8):
        n = a / np.sqrt(1 - e2 * np.sin(lat) ** 2)
        h = p / np.cos(lat) - n
        lat = np.arctan2(z, p * (1 - e2 * n / (n + h)))
    return np.degrees(lat), np.degrees(lon)


def _helmert(X, p, inverse=False):
    tx, ty, tz, rx, ry, rz, s = p
    rx, ry, rz = (math.radians(v / 3600) for v in (rx, ry, rz))
    s = 1 + s * 1e-6
    R = np.array([[1, -rz, ry], [rz, 1, -rx], [-ry, rx, 1]])
    T = np.array([tx, ty, tz])[:, None]
    X = np.asarray(X).reshape(3, -1)
    if not inverse:
        return s * R @ X + T
    return np.linalg.solve(s * R, X - T)


# LCC 2SP parameters of EPSG:31370
_LAT1, _LAT2 = 49.8333339, 51.16666723333333
_LAT0L, _LON0L = 90.0, 4.367486666666666
_X0, _Y0 = 150000.013, 5400088.438


def _lcc_consts():
    a, f = INTL
    e = math.sqrt(f * (2 - f))

    def m(p):
        return math.cos(p) / math.sqrt(1 - e * e * math.sin(p) ** 2)

    def t(p):
        return math.tan(math.pi / 4 - p / 2) / ((1 - e * math.sin(p)) / (1 + e * math.sin(p))) ** (e / 2)

    p1, p2, p0 = map(math.radians, (_LAT1, _LAT2, _LAT0L))
    n = (math.log(m(p1)) - math.log(m(p2))) / (math.log(t(p1)) - math.log(t(p2)))
    F = m(p1) / (n * t(p1) ** n)
    r0 = a * F * t(p0) ** n if _LAT0L < 90 else 0.0
    return a, e, n, F, r0


_A, _E, _N, _F, _R0 = _lcc_consts()


def wgs84_to_l72(lat, lon):
    lat = np.atleast_1d(np.asarray(lat, float))
    lon = np.atleast_1d(np.asarray(lon, float))
    X = _geo_to_ecef(lat, lon, 0 * lat, WGS84)
    Xb = _helmert(X, TOWGS84, inverse=True)
    blat, blon = _ecef_to_geo(Xb, INTL)
    p = np.radians(blat)
    t = np.tan(np.pi / 4 - p / 2) / ((1 - _E * np.sin(p)) / (1 + _E * np.sin(p))) ** (_E / 2)
    r = _A * _F * t ** _N
    th = _N * np.radians(blon - _LON0L)
    return _X0 + r * np.sin(th), _Y0 + _R0 - r * np.cos(th)


def l72_to_wgs84(x, y):
    x = np.atleast_1d(np.asarray(x, float))
    y = np.atleast_1d(np.asarray(y, float))
    dx, dy = x - _X0, _R0 - (y - _Y0)
    r = np.sign(_N) * np.hypot(dx, dy)
    th = np.arctan2(dx, dy)
    t = (r / (_A * _F)) ** (1 / _N)
    lon = th / _N + math.radians(_LON0L)
    p = np.pi / 2 - 2 * np.arctan(t)
    for _ in range(10):
        p = np.pi / 2 - 2 * np.arctan(t * ((1 - _E * np.sin(p)) / (1 + _E * np.sin(p))) ** (_E / 2))
    Xb = _geo_to_ecef(np.degrees(p), np.degrees(lon), 0 * p, INTL)
    X = _helmert(Xb, TOWGS84)
    return _ecef_to_geo(X, WGS84)


def l72_to_xy(x, y):
    lat, lon = l72_to_wgs84(x, y)
    return ll_to_xy(lat, lon)


def xy_to_l72(x, y):
    lat, lon = xy_to_ll(x, y)
    return wgs84_to_l72(lat, lon)


if __name__ == '__main__':
    # round trip check
    lx, ly = wgs84_to_l72(LAT0, LON0)
    print('town hall L72', lx, ly)
    print('back', l72_to_wgs84(lx, ly))
