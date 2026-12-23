//go:build linux

package s3

import (
	"errors"
	"syscall"
	"unsafe"
)

type AttributeWriter struct{}

func (writer AttributeWriter) Write(path string, data []byte) error {
	file, fileErr := syscall.BytePtrFromString(path)
	name, nameErr := syscall.BytePtrFromString(AttributeReader{}.name())
	err := errors.Join(fileErr, nameErr)
	if err != nil {
		return err
	}
	_, _, errno := syscall.Syscall6(syscall.SYS_LSETXATTR, uintptr(unsafe.Pointer(file)), uintptr(unsafe.Pointer(name)), uintptr(unsafe.Pointer(&data[0])), uintptr(len(data)), 0, 0)
	return writer.failure(errno)
}

func (AttributeWriter) failure(errno syscall.Errno) error {
	if errno != 0 {
		return errno
	}
	return nil
}
