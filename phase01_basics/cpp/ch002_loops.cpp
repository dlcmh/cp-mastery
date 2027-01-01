#include "cp.hpp"

void solve() {
    int n;
    cin >> n;

    vector<i64> a(n);
    for (auto& x : a) {
        cin >> x;
    }

    // 1. Classic accumulation & conditional counting loop
    i64 total_sum = 0;
    int pos_count = 0;
    for (i64 x : a) {
        total_sum += x;
        if (x > 0) {
            ++pos_count;
        }
    }

    // 2. C++23 ranges equivalent for even-number summation
    auto evens = a | views::filter([](i64 x) { return x % 2 == 0; });
    i64 even_sum = accumulate(evens.begin(), evens.end(), 0LL);

    dbg(total_sum);
    dbg(pos_count);
    dbg(even_sum);

    cout << total_sum << ' ' << pos_count << ' ' << even_sum << '\n';
}

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int t = 1;
    cin >> t;
    while (t--) {
        solve();
    }
    return 0;
}
