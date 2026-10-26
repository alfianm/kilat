package team

import (
	"errors"
	"fmt"
)

// Team menyimpan data contoh.
type Team struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("team: not found")

func Find(items []Team, id int) (*Team, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
