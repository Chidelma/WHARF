//go:build darwin

package s3

import (
	"errors"
	"slices"
	"syscall"
	"unsafe"
)

type AttributeWriter struct{}

func (AttributeWriter) nativeKinds() []string {
	return []string{"apfs", "hfs"}
}

func (AttributeWriter) noFollow() uintptr {
	return 1
}

func (writer AttributeWriter) Write(path string, data []byte) error {
	err := writer.checkNative(path)
	if err != nil {
		return err
	}
	return writer.set(path, data)
}

func (writer AttributeWriter) checkNative(path string) error {
	status := syscall.Statfs_t{}
	err := syscall.Statfs(path, &status)
	return errors.Join(err, writer.native(slices.Contains(writer.nativeKinds(), writer.kind(status.Fstypename[:]))))
}

func (AttributeWriter) kind(name []int8) string {
	letters := []byte{}
	for index := 0; index < len(name) && name[index] != 0; index++ {
		letters = append(letters, byte(name[index]))
	}
	return string(letters)
}

func (AttributeWriter) native(native bool) error {
	if !native {
		return errors.ErrUnsupported
	}
	return nil
}

func (writer AttributeWriter) set(path string, data []byte) error {
	file, fileErr := syscall.BytePtrFromString(path)
	name, nameErr := syscall.BytePtrFromString(AttributeReader{}.name())
	err := errors.Join(fileErr, nameErr)
	if err != nil {
		return err
	}
	_, _, errno := syscall.Syscall6(syscall.SYS_SETXATTR, uintptr(unsafe.Pointer(file)), uintptr(unsafe.Pointer(name)), uintptr(unsafe.Pointer(&data[0])), uintptr(len(data)), 0, writer.noFollow())
	return writer.failure(errno)
}

func (AttributeWriter) failure(errno syscall.Errno) error {
	if errno != 0 {
		return errno
	}
	return nil
}
