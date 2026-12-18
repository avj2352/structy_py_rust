from typing import List


# max_value function
def max_value(nums: List):
    max_num = float("-inf")
    for num in nums:
        if num > max_num:
            max_num = num
    return max_num


# testing

if __name__ == "__main__":
    # list: List  = [4, 7, 2, 8, 10, 9]
    # list: List = [10, 5, 40, 40.3]
    list = [-5, -2, -1, -11]
    result = max_value(nums=list)
    print(f"max_value is : {result}")
