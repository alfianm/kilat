package comment

import (
	"errors"
	"fmt"
)

// Comment menyimpan data contoh.
type Comment struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("comment: not found")

func Find(items []Comment, id int) (*Comment, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
