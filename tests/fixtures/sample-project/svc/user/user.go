package user

import (
	"errors"
	"fmt"
)

// User menyimpan data contoh.
type User struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("user: not found")

func Find(items []User, id int) (*User, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
