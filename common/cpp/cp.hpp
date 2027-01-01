#pragma once

#include <algorithm>
#include <array>
#include <bit>
#include <bitset>
#include <cassert>
#include <cmath>
#include <cstdint>
#include <deque>
#include <functional>
#include <iomanip>
#include <iostream>
#include <limits>
#include <map>
#include <numeric>
#include <queue>
#include <ranges>
#include <set>
#include <span>
#include <stack>
#include <string>
#include <string_view>
#include <tuple>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <vector>

using namespace std;

using i64 = long long;
using u64 = unsigned long long;
using f64 = double;

#ifdef LOCAL
template <typename T> void _dbg_print(const T& x) {
    cerr << x;
}
template <typename A, typename B> void _dbg_print(const pair<A, B>& p) {
    cerr << '(' << p.first << ", " << p.second << ')';
}
template <ranges::range R>
    requires(!same_as<R, string> && !same_as<R, string_view>)
void _dbg_print(const R& r) {
    cerr << '[';
    bool first = true;
    for (const auto& x : r) {
        if (!first)
            cerr << ", ";
        _dbg_print(x);
        first = false;
    }
    cerr << ']';
}
#define dbg(x)                                                                                     \
    do {                                                                                           \
        cerr << "[DBG] " << #x << " = ";                                                           \
        _dbg_print(x);                                                                             \
        cerr << '\n';                                                                              \
    } while (0)
#else
#define dbg(x) ((void)0)
#endif
