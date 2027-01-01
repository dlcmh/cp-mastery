#include "cp.hpp"

namespace {

struct RangeStats {
    i64 min_val;
    i64 max_val;
    i64 pos_gcd;
};

i64 gcd_i64(i64 a, i64 b) noexcept {
    a = a < 0 ? -a : a;
    b = b < 0 ? -b : b;
    while (b != 0) {
        i64 r = a % b;
        a = b;
        b = r;
    }
    return a;
}

RangeStats analyze_slice(span<const i64> data) noexcept {
    RangeStats stats{data.front(), data.front(), 0};
    for (i64 x : data) {
        stats.min_val = min(stats.min_val, x);
        stats.max_val = max(stats.max_val, x);
        if (x > 0) {
            stats.pos_gcd = gcd_i64(stats.pos_gcd, x);
        }
    }
    return stats;
}

void solve() {
    int n = 0;
    if (!(cin >> n) || n <= 0) {
        return;
    }

    vector<i64> a(static_cast<size_t>(n));
    for (i64& x : a) {
        cin >> x;
    }

    RangeStats stats = analyze_slice(a);

    dbg(stats.min_val);
    dbg(stats.max_val);
    dbg(stats.pos_gcd);

    cout << stats.min_val << ' ' << stats.max_val << ' ' << stats.pos_gcd << '\n';
}

} // namespace

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int t = 0;
    if (!(cin >> t)) {
        return 0;
    }
    while (t-- > 0) {
        solve();
    }
    return 0;
}