#include <iostream>
#include <vector>
#include <utility>

void selectionSort(std::vector<int>& arr) {
    int n = arr.size();
    for (int i = 0; i < n - 1; ++i) {
        int minIdx = i;
        for (int j = i + 1; j < n; ++j) {
            if (arr[j] < arr[minIdx]) {
                minIdx = j;
            }
        }
        std::swap(arr[i], arr[minIdx]);
    }
}

int partition(std::vector<int>& arr, int low, int high) {
    int pivot = arr[high];
    int i = low - 1;
    
    for (int j = low; j < high; ++j) {
        if (arr[j] < pivot) {
            ++i;
            std::swap(arr[i], arr[j]);
        }
    }
    std::swap(arr[i + 1], arr[high]);
    return i + 1;
}

void quickSortImpl(std::vector<int>& arr, int low, int high) {
    if (low < high) {
        int pi = partition(arr, low, high);
        quickSortImpl(arr, low, pi - 1);
        quickSortImpl(arr, pi + 1, high);
    }
}

void quickSort(std::vector<int>& arr) {
    if (!arr.empty()) {
        quickSortImpl(arr, 0, static_cast<int>(arr.size()) - 1);
    }
}

void printArray(const std::vector<int>& arr) {
    for (int num : arr) {
        std::cout << num << " ";
    }
    std::cout << "\n";
}

int main() {
    std::vector<int> selectionData = {64, 25, 12, 22, 11};
    std::vector<int> quickData = {10, 7, 8, 9, 1, 5};

    std::cout << "=== Selection Sort ===\n";
    std::cout << "Before: ";
    printArray(selectionData);
    selectionSort(selectionData);
    std::cout << "After:  ";
    printArray(selectionData);

    std::cout << "\n=== Quick Sort ===\n";
    std::cout << "Before: ";
    printArray(quickData);
    quickSort(quickData);
    std::cout << "After:  ";
    printArray(quickData);

    return 0;
}