import math


# using for loop
# Complexity: T: O(n), S: O(1)
def is_prime(n) -> bool:
    # edge case
    if n < 2:
        return False
    # linear search -> optimised
    sqrt = int(math.sqrt(n))
    for num in range(2, sqrt + 1):
        if n % num == 0:
            return False
    # default return number is prime
    return True


# testing
if __name__ == "__main__":
    test = 1
    result = is_prime(n=test)
    print(f"The Number {test} is -> {'Prime' if result else 'Not Prime'}")
