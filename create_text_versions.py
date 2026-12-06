from os import walk

for dir, subdir_list, file_list in walk("src/"):
	for file in file_list:
		with open(f"src/{file}", "r") as rust_file:
			text = rust_file.read()
		with open(f"text_versions/{file[:-3]}.txt", "w") as text_file:
			text_file.write(text)