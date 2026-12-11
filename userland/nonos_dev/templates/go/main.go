// A NØNOS app: it counts its runs in a file of its own and says how many.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	runs := uint64(0)
	b, err := os.ReadFile("runs")
	if err == nil {
		runs, err = strconv.ParseUint(strings.TrimSpace(string(b)), 10, 64)
	} else if os.IsNotExist(err) {
		err = nil
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "app-name: runs:", err)
		os.Exit(1)
	}
	runs++
	if err := os.WriteFile("runs", []byte(fmt.Sprintf("%d\n", runs)), 0o644); err != nil {
		fmt.Fprintln(os.Stderr, "app-name: runs:", err)
		os.Exit(1)
	}
	fmt.Printf("app-name has run %d time(s)\n", runs)
}
