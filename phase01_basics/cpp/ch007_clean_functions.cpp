#include <algorithm>
#include <iostream>
#include <vector>
using namespace std;

// One function = one job
vector<int> read_array() {
    int n;
    cin >> n;
    vector<int> arr(n);
    for (int i = 0; i < n; i++) {
        cin >> arr[i];
    }
    return arr;
}

int find_min(const vector<int>& arr) {
    return *min_element(arr.begin(), arr.end());
}

int find_max(const vector<int>& arr) {
    return *max_element(arr.begin(), arr.end());
}

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    vector<int> arr = read_array();
    cout << find_max(arr) - find_min(arr) << '\n';
    return 0;
}
