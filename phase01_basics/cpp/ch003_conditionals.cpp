#include "cp.hpp"

namespace {

constexpr string_view classify_tier(i64 rating, int verified) noexcept {
    if (rating < 0) {
        return "INVALID";
    }
    if (rating >= 2400) {
        return verified ? "GRANDMASTER+" : "GRANDMASTER";
    }
    if (rating >= 1900) {
        return "CANDIDATE";
    }
    if (rating >= 1200) {
        return "SPECIALIST";
    }
    return "NEWBIE";
}

} // namespace

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int n = 0;
    if (!(cin >> n)) {
        return 0;
    }

    for (int i = 0; i < n; ++i) {
        i64 rating = 0;
        int verified = 0;
        cin >> rating >> verified;

        auto tier = classify_tier(rating, verified);
        dbg(i);
        dbg(rating);
        dbg(verified);
        dbg(tier);
        cout << tier << '\n';
    }

    return 0;
}