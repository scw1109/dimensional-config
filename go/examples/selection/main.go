package main

import (
	"fmt"
	dc "github.com/scw1109/dimensional-config/go"
	"log"
)

func main() {
	c, err := dc.LoadString(`dimensions { dimension-keys = [env], available-dimensions { env = [prod] } }
greeting = hello
"dimension:env=prod" { greeting = welcome }`, dc.HOCON)
	if err != nil {
		log.Fatal(err)
	}
	defer c.Close()
	selected, err := c.Selector()
	if err != nil {
		log.Fatal(err)
	}
	defer selected.Close()
	if err := selected.Set("env", "prod"); err != nil {
		log.Fatal(err)
	}
	greeting, err := selected.GetString("greeting")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(greeting)
}
