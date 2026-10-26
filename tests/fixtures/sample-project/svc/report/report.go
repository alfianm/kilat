package report

import (
	"errors"
	"fmt"
)

// Report menyimpan data contoh.
type Report struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("report: not found")

func Find(items []Report, id int) (*Report, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
