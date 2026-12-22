//go:build darwin

package s3

import (
	"errors"
	"syscall"
	"unsafe"
)

type AttributeReader struct{}

func (AttributeReader) name() string {
	return "user.wharf.s3"
}

func (AttributeReader) mostBytes() int {
	return 8192
}

func (AttributeReader) noFollow() uintptr {
	return 1
}

func (reader AttributeReader) Read(path string) []byte {
	file, fileErr := syscall.BytePtrFromString(path)
	name, nameErr := syscall.BytePtrFromString(reader.name())
	return reader.readNamed(file, name, errors.Join(fileErr, nameErr))
}

func (reader AttributeReader) readNamed(file *byte, name *byte, unnamed error) []byte {
	if unnamed != nil {
		return nil
	}
	buffer := make([]byte, reader.mostBytes())
	count, _, errno := syscall.Syscall6(syscall.SYS_GETXATTR, uintptr(unsafe.Pointer(file)), uintptr(unsafe.Pointer(name)), uintptr(unsafe.Pointer(&buffer[0])), uintptr(len(buffer)), 0, reader.noFollow())
	return reader.filled(buffer, int(count), errno)
}

func (AttributeReader) filled(buffer []byte, count int, errno syscall.Errno) []byte {
	if errno != 0 {
		return nil
	}
	return buffer[:count]
}
