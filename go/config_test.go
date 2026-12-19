package dimensionalconfig

import (
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"sync"
	"testing"
)

func TestConformance(t *testing.T) {
	c, err := Load("../rust/tests/fixtures/scenarios/all.conf", HOCON)
	if err != nil {
		t.Fatal(err)
	}
	defer c.Close()
	cases := map[string][]string{"environment": {"prod", "staging", "dev"}, "cluster": {"us-west-1", "us-east-1", "eu-west-2"}, "locale": {"en-US", "en-GB", "zh-TW"}, "tenant": {"client-1", "client-2"}, "canary": {"normal", "canary-1", "canary-10", "canary-25", "canary-50", "canary-75"}, "bucket": {"normal", "bucket-1", "bucket-2"}}
	for key, values := range cases {
		for _, value := range values {
			s, err := c.Selector()
			if err != nil {
				t.Fatal(err)
			}
			if err = s.Set(key, value); err != nil {
				t.Fatal(err)
			}
			got, err := s.GetString("app." + key)
			if err != nil || got != value {
				t.Fatalf("%s=%s: %q %v", key, value, got, err)
			}
			retained, err := s.GetString("app.retained")
			if err != nil || retained != "base" {
				t.Fatal(retained, err)
			}
			s.Close()
		}
	}
	s, err := c.Selector()
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	for k, v := range map[string]string{"environment": "prod", "cluster": "us-west-1", "locale": "en-GB", "tenant": "client-1", "canary": "canary-25", "bucket": "bucket-2"} {
		if err := s.Set(k, v); err != nil {
			t.Fatal(err)
		}
	}
	if got, err := s.GetString("app.winner"); err != nil || got != "combined" {
		t.Fatal(got, err)
	}
	if err := s.Set("environment", "typo"); err != nil {
		t.Fatal(err)
	}
	if got, err := s.GetString("app.environment"); err != nil || got != "default" {
		t.Fatal(got, err)
	}
	if got, err := c.GetString("app.environment"); err != nil || got != "default" {
		t.Fatal(got, err)
	}
	c.Close()
	if got, err := s.GetString("app.retained"); err != nil || got != "base" {
		t.Fatal(got, err)
	}
}
func TestTypesAndErrors(t *testing.T) {
	c, err := LoadString(`text = hello
count = 42
ratio = 1.5
enabled = true
empty = null
values = [1, false, {x = "y"}]
nested { key = value }
"literal.key" = 123`, HOCON)
	if err != nil {
		t.Fatal(err)
	}
	defer c.Close()
	if v, e := c.GetString("text"); e != nil || v != "hello" {
		t.Fatal(v, e)
	}
	if v, e := c.GetInt("count"); e != nil || v != 42 {
		t.Fatal(v, e)
	}
	if v, e := c.GetFloat("ratio"); e != nil || v != 1.5 {
		t.Fatal(v, e)
	}
	if v, e := c.GetBool("enabled"); e != nil || !v {
		t.Fatal(v, e)
	}
	m, e := c.ToMap()
	if e != nil {
		t.Fatal(e)
	}
	want := map[string]any{"text": "hello", "count": json.Number("42"), "ratio": json.Number("1.5"), "enabled": true, "empty": nil, "values": []any{json.Number("1"), false, map[string]any{"x": "y"}}, "nested": map[string]any{"key": "value"}, "literal.key": json.Number("123")}
	if !reflect.DeepEqual(m, want) {
		t.Fatalf("%#v", m)
	}
	if _, e := c.GetInt("missing"); e == nil {
		t.Fatal("missing accepted")
	}
	if _, e := c.GetBool("nested"); e == nil {
		t.Fatal("wrong type accepted")
	}
	if _, e := LoadString("dimensions { dimension-keys = [", HOCON); e == nil {
		t.Fatal("invalid input accepted")
	}
	if _, e := LoadString("x\x00y", HOCON); e == nil {
		t.Fatal("NUL accepted")
	}
	c.Close()
	if _, e := c.ToMap(); e == nil {
		t.Fatal("closed handle accepted")
	}
}
func TestFormatsAndIncludes(t *testing.T) {
	for _, tc := range []struct {
		f     Format
		input string
	}{{JSON, `{"x":42}`}, {TOML, `x = 42`}, {YAML, `x: 42`}} {
		c, e := LoadString(tc.input, tc.f)
		if e != nil {
			t.Fatal(e)
		}
		if v, e := c.GetInt("x"); e != nil || v != 42 {
			t.Fatal(v, e)
		}
		c.Close()
	}
	dir := t.TempDir()
	if e := os.WriteFile(filepath.Join(dir, "common.conf"), []byte("base = hello\n"), 0600); e != nil {
		t.Fatal(e)
	}
	path := filepath.Join(dir, "main.conf")
	if e := os.WriteFile(path, []byte("include \"common.conf\"\nresult = ${base}\n"), 0600); e != nil {
		t.Fatal(e)
	}
	c, e := Load(path, HOCON)
	if e != nil {
		t.Fatal(e)
	}
	defer c.Close()
	if v, e := c.GetString("result"); e != nil || v != "hello" {
		t.Fatal(v, e)
	}
}
func TestConcurrentAccess(t *testing.T) {
	c, e := LoadString("x=1", HOCON)
	if e != nil {
		t.Fatal(e)
	}
	defer c.Close()
	var wg sync.WaitGroup
	for i := 0; i < 20; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := 0; j < 20; j++ {
				if _, e := c.GetInt("x"); e != nil {
					t.Error(e)
				}
				if _, e := c.GetInt("missing"); e == nil {
					t.Error("missing accepted")
				}
			}
		}()
	}
	wg.Wait()
}
