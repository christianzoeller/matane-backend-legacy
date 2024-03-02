package main

import (
	"bytes"
	"dictionary-importer/jmdict"
	"dictionary-importer/kanjidic"
	"encoding/json"
	"encoding/xml"
	"log"
	"math/big"
	"os"
)

func main() {
	args := os.Args[1:]
	if len(args) != 3 {
		log.Fatal("Usage: dictionary-importer <mode> <input file> <output file>")
	}

	mode := args[0]
	isKanjidic := false
	if mode == "kanjidic" {
		isKanjidic = true
	} else if mode != "jmdict" {
		log.Fatal("Invalid mode: Only 'kanjidic' and 'jmdict' are supported.")
	}

	in := args[1]
	out := args[2]

	log.Printf("Parsing %s...", in)

	data, err := os.ReadFile(in)
	if err != nil {
		log.Fatal(err)
	}

	var output []byte
	if isKanjidic {
		output = parseKanjidic(data, in, out)
	} else {
		output = parseJmdict(data, in, out)
	}

	// Write to publicly readable but not editable JSON file
	err = os.WriteFile(out, output, 0644)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Successfully wrote to %s", out)
}

func parseKanjidic(data []byte, in string, out string) []byte {
	var k kanjidic.File
	err := xml.Unmarshal(data, &k)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Parsed %d characters from %s", len(k.Characters), in)

	log.Print("Setting IDs for characters...")
	characters := make([]kanjidic.Character, len(k.Characters))
	for i, c := range k.Characters {
		for _, cp := range c.CodePoints {
			if cp.Type == "ucs" {
				id := new(big.Int)
				id, success := id.SetString(cp.Value, 16)
				if success && id.IsInt64() {
					intId := int(id.Int64())
					c.Id = intId
					characters[i] = c
				}

				break
			}
		}
	}

	k.Characters = characters

	log.Printf("Writing to %s...", out)

	output, err := json.Marshal(k)
	if err != nil {
		log.Fatal(err)
	}

	return output
}

func parseJmdict(data []byte, in string, out string) []byte {
	decoder := xml.NewDecoder(bytes.NewBuffer(data))
	decoder.Entity = jmdict.EntityReferences

	var j jmdict.File
	err := decoder.Decode(&j)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Parsed %d entries from %s", len(j.Entries), in)

	log.Printf("Writing to %s...", out)

	output, err := json.Marshal(j)
	if err != nil {
		log.Fatal(err)
	}

	return output
}
