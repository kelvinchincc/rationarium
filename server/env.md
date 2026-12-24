# Enviroment Variables of Rationarium Server

## Variables

These are the environment variables used by the Rationarium server. You can set these variables in a `.env` file in the
root of the project, or you can set them in your shell before running the server.

### JWT_SECRET

This is the secret key used to sign and verify JWT tokens. It should be a long, random string. You can generate a new
secret using the following command:

```bash
openssl rand -hex 32
```

### INITIAL_USERNAME

This is the username of the initial user that will be created when the server starts for the first time. You can change
this to any username you want.

### INITIAL_PASSWORD

This is the password of the initial user that will be created when the server starts for the first time. You can change
this to any password you want.

> **Note:**
>
> Change password after first login is recommended for security reasons.

### RUST_LOG

This variable sets the logging level for the Rationarium server and the Poem framework. You can adjust the logging level
to control the verbosity of the logs. For example:

```bash
RUST_LOG=rationarium=debug,poem::server=debug
```

## Example `.env` File

```env
RUST_LOG=rationarium=debug,poem::server=debug
JWT_SECRET=abcd1234efgh5678ijkl9012mnop3456qrst7890uvwx1234yzab5678cdef9012
INITIAL_USERNAME=admin
INITIAL_PASSWORD=securepassword123
```
