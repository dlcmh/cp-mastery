#include <iostream>
#include <vector>
using namespace std;

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int n;
    cin >> n;

    vector<int> arr(n);
    for (int i = 0; i < n; i++) {
        cin >> arr[i];
    }

    // Correct loop bound: i < n, not i <= n.
    for (int i = 0; i < n; i++) {
        cout << arr[i] << '\n';
    }
    return 0;
}
