import sys

id_counts = {}

filename = sys.argv[1]
with open(filename, 'r') as file:
    for line in file:
        ID = line.strip()
        id_counts[ID] = id_counts.get(ID, 0) + 1

sorted_ids = sorted(id_counts.items(), key = lambda item: item[1], reverse=True)

product = 1

print("Most Common IDs")
for id_count in sorted_ids[:3]:
    print("ID:", id_count[0])
    product *= int(id_count[0])

print("Product:", product)

print("")
product = 1

print("Least Common IDs")
for id_count in sorted_ids[-3:]:
    print("ID:", id_count[0])
    product *= int(id_count[0])

print("Product:", product)
