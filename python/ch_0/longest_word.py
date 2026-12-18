from typing import List


# init
def longest_word(sentence: str) -> str:
    str_list: List[str] = sentence.split(" ")
    # print(f"list is {str_list}")
    max_len = 0
    longest_word = ""
    for word in str_list:
        if len(word) >= max_len:
            max_len = len(word)
            longest_word = word
    return longest_word


if __name__ == "__main__":
    # test
    test_01 = "what a wonderful world"
    test_02 = "have a nice day"
    test_03 = "the quick brown fox jumped over the lazy dog"
    test_04 = "who did eat the ham"
    test_05 = "potato"

    result = longest_word(sentence=test_03)
    print(f"Longest word is -> {result}")
