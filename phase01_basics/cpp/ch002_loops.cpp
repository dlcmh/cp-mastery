#include <iostream>
using namespace std;

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int n;
    cin >> n;

    long long total = 0;
    int even_count = 0;
    for (int i = 0; i < n; i++) {
        long long x;
        cin >> x;
        total += x;
        if (x % 2 == 0) {
            even_count++;
        }
    }

    cout << total << ' ' << even_count << '\n';
    return 0;
}
