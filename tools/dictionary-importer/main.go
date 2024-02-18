package main

import (
	"dictionary-importer/kanjidic"
	"encoding/json"
	"encoding/xml"
	"log"
	"os"
)

func main() {
	args := os.Args[1:]
	if len(args) != 2 {
		log.Fatal("Usage: dictionary-importer <input file> <output file>")
	}

	in := args[0]
	out := args[1]

	log.Printf("Parsing %s...", in)

	data, err := os.ReadFile(in)
	if err != nil {
		log.Fatal(err)
	}

	var k kanjidic.File
	err = xml.Unmarshal(data, &k)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Parsed %d characters from %s", len(k.Characters), in)

	log.Printf("Writing to %s...", out)

	bytes, err := json.Marshal(k)
	if err != nil {
		log.Fatal(err)
	}

	// Write to publicly readable but not editable JSON file
	err = os.WriteFile(out, bytes, 0644)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Successfully wrote to %s", out)
}
