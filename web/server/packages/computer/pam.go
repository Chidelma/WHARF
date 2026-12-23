//go:build cgo && (darwin || linux)

package computer

/*
#cgo linux LDFLAGS: -ldl
#include <dlfcn.h>
#include <stdlib.h>
#include <string.h>

#ifdef __APPLE__
#define WHARF_PAM_LIBRARY "/usr/lib/libpam.2.dylib"
#define WHARF_PAM_SERVICE "checkpw"
#else
#define WHARF_PAM_LIBRARY "libpam.so.0"
#define WHARF_PAM_SERVICE "login"
#endif

#define WHARF_PAM_SUCCESS 0
#define WHARF_PAM_BUFFER_ERROR 5
#define WHARF_PAM_PASSWORD_ITEM 6
#define WHARF_PAM_HIDDEN_QUESTION 1
#define WHARF_PAM_SHOWN_QUESTION 2

struct wharf_message { int style; const char *text; };
struct wharf_response { char *text; int code; };
struct wharf_conversation {
	int (*talk)(int, const struct wharf_message **, struct wharf_response **, void *);
	void *data;
};
struct wharf_answers { const char *user; const char *password; };

static char *wharfReply(int style, const struct wharf_answers *answers) {
	if (style == WHARF_PAM_HIDDEN_QUESTION) return strdup(answers->password);
	if (style == WHARF_PAM_SHOWN_QUESTION) return strdup(answers->user);
	return NULL;
}

static int wharfTalk(int count, const struct wharf_message **messages, struct wharf_response **responses, void *data) {
	if (count < 1 || messages == NULL) return WHARF_PAM_BUFFER_ERROR;
	struct wharf_response *replies = calloc((size_t)count, sizeof(struct wharf_response));
	if (replies == NULL) return WHARF_PAM_BUFFER_ERROR;
	for (int index = 0; index < count; index++) replies[index].text = wharfReply(messages[index]->style, data);
	*responses = replies;
	return WHARF_PAM_SUCCESS;
}

static int wharfPamPresent(void) {
	return dlopen(WHARF_PAM_LIBRARY, RTLD_NOW | RTLD_LOCAL) != NULL;
}

static int wharfPamCheck(const char *user, const char *password) {
	void *library = dlopen(WHARF_PAM_LIBRARY, RTLD_NOW | RTLD_LOCAL);
	if (library == NULL) return -1;
	int (*start)(const char *, const char *, const struct wharf_conversation *, void **) = dlsym(library, "pam_start");
	int (*setItem)(void *, int, const void *) = dlsym(library, "pam_set_item");
	int (*authenticate)(void *, int) = dlsym(library, "pam_authenticate");
	int (*account)(void *, int) = dlsym(library, "pam_acct_mgmt");
	int (*end)(void *, int) = dlsym(library, "pam_end");
	if (!start || !setItem || !authenticate || !account || !end) return -1;
	struct wharf_answers answers = { user, password };
	struct wharf_conversation conversation = { wharfTalk, &answers };
	void *handle = NULL;
	int result = start(WHARF_PAM_SERVICE, user, &conversation, &handle);
	if (result != WHARF_PAM_SUCCESS) return result;
	setItem(handle, WHARF_PAM_PASSWORD_ITEM, password);
	result = authenticate(handle, 0);
	if (result == WHARF_PAM_SUCCESS) result = account(handle, 0);
	end(handle, result);
	return result;
}
*/
import "C"

import "unsafe"

type Pam struct{}

func (Pam) Present() bool {
	return C.wharfPamPresent() != 0
}

func (Pam) Check(user string, password string) bool {
	name, secret := C.CString(user), C.CString(password)
	defer C.free(unsafe.Pointer(name))
	defer C.free(unsafe.Pointer(secret))
	return C.wharfPamCheck(name, secret) == C.WHARF_PAM_SUCCESS
}
