#include <algorithm>
#include <array>
#include <iostream>

using namespace std;

void printData(const array<int, 15>& data) {
    for (int value : data) {
        cout << value << ' ';
    }
    cout << '\n';
}

int main() {
    array<int, 15> data;

    cout << "Masukkan 15 bilangan bulat: ";
    for (size_t i = 0; i < data.size(); ++i) {
        if (i > 0) {
            cin >> ws;
            if (cin.peek() == ',') {
                cin.get();
            }
        }

        if (!(cin >> data[i])) {
            cerr << "Input tidak valid. Masukkan 15 bilangan bulat.\n";
            return 1;
        }
    }

    cout << "Data awal: ";
    printData(data);

    for (size_t i = 0; i < data.size() - 1; ++i) {
        size_t minIndex = i;
        for (size_t j = i + 1; j < data.size(); ++j) {
            if (data[j] < data[minIndex]) {
                minIndex = j;
            }
        }

        swap(data[i], data[minIndex]);
        cout << "Langkah " << i + 1 << ": ";
        printData(data);
    }

    cout << "Data terurut: ";
    printData(data);
}