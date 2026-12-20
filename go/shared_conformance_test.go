package dimensionalconfig

import (
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

type corpusCase struct {
	ID            string            `json:"id"`
	Format        string            `json:"format"`
	Fixture       string            `json:"fixture"`
	Selector      map[string]string `json:"selector"`
	Expected      map[string]any    `json:"expected"`
	ExpectedAny   []map[string]any  `json:"expected_any"`
	ErrorContains []string          `json:"error_contains"`
	GetterError   *struct {
		Path     string `json:"path"`
		Contains string `json:"contains"`
	} `json:"getter_error"`
}

func TestSharedCorpus(t *testing.T) {
	root := filepath.Join("..", "tests", "conformance")
	file, err := os.Open(filepath.Join(root, "cases.json"))
	if err != nil {
		t.Fatal(err)
	}
	defer file.Close()
	var cases []corpusCase
	decoder := json.NewDecoder(file)
	decoder.UseNumber()
	if err := decoder.Decode(&cases); err != nil {
		t.Fatal(err)
	}
	if len(cases) != 10 {
		t.Fatalf("unexpected case count: %d", len(cases))
	}
	formats := map[string]Format{"hocon": HOCON, "json": JSON, "toml": TOML, "yaml": YAML}
	seen := make(map[string]bool)
	for _, c := range cases {
		if seen[c.ID] {
			t.Fatalf("duplicate case ID: %s", c.ID)
		}
		seen[c.ID] = true
		c := c
		t.Run(c.ID, func(t *testing.T) {
			format, ok := formats[c.Format]
			if !ok {
				t.Fatalf("unexpected unsupported format: %s", c.Format)
			}
			config, err := Load(filepath.Join(root, c.Fixture), format)
			if len(c.ErrorContains) != 0 {
				if err == nil {
					config.Close()
					t.Fatal("expected error")
				}
				for _, expected := range c.ErrorContains {
					if strings.Contains(strings.ToLower(err.Error()), strings.ToLower(expected)) {
						return
					}
				}
				t.Fatalf("unexpected error: %v", err)
			}
			if err != nil {
				t.Fatal(err)
			}
			defer config.Close()
			selected, err := config.Selector()
			if err != nil {
				t.Fatal(err)
			}
			defer selected.Close()
			for key, value := range c.Selector {
				if err := selected.Set(key, value); err != nil {
					t.Fatal(err)
				}
			}
			actual, err := selected.ToMap()
			if err != nil {
				t.Fatal(err)
			}
			match := reflect.DeepEqual(actual, c.Expected)
			for _, expected := range c.ExpectedAny {
				match = match || reflect.DeepEqual(actual, expected)
			}
			if !match {
				t.Fatalf("unexpected result: %#v", actual)
			}
			if c.ID == "typed-getters" {
				if v, e := selected.GetString("text"); e != nil || v != c.Expected["text"] {
					t.Fatalf("text: %v %v", v, e)
				}
				if v, e := selected.GetInt("count"); e != nil || json.Number("42") != c.Expected["count"] || v != 42 {
					t.Fatalf("count: %v %v", v, e)
				}
				if v, e := selected.GetFloat("ratio"); e != nil || json.Number("1.5") != c.Expected["ratio"] || v != 1.5 {
					t.Fatalf("ratio: %v %v", v, e)
				}
				if v, e := selected.GetBool("enabled"); e != nil || v != c.Expected["enabled"] {
					t.Fatalf("enabled: %v %v", v, e)
				}
			}
			if c.GetterError != nil {
				if _, err := selected.GetInt(c.GetterError.Path); err == nil || !strings.Contains(err.Error(), c.GetterError.Contains) {
					t.Fatalf("unexpected getter error: %v", err)
				}
			}
		})
	}
	t.Log("shared corpus: 0 skipped")
}
