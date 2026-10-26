package project

import (
	"errors"
	"fmt"
)

// Project menyimpan data contoh.
type Project struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("project: not found")

func Find(items []Project, id int) (*Project, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
