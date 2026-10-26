package session

import (
	"errors"
	"fmt"
)

// Session menyimpan data contoh.
type Session struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("session: not found")

func Find(items []Session, id int) (*Session, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
