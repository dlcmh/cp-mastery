#include "cp.hpp"

void solve() {
    int n;
    cin >> n;

    vector<i64> a(n);
    for (auto& x : a) {
        cin >> x;
    }

    dbg(a); // Prints to stderr locally; stripped automatically in release builds

    i64 total = accumulate(a.begin(), a.end(), 0LL);
    cout << total << '\n';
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
