package main

import (
	"errors"
	"fmt"
)

// User menyimpan data pengguna.
type User struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("tidak ditemukan")

func Find(users []User, id int) (*User, error) {
	for i := range users {
		if users[i].ID == id {
			return &users[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}

func main() {
	u, err := Find([]User{{ID: 1, Name: "a"}}, 1)
	fmt.Println(u, err, true, 3.14)
}
