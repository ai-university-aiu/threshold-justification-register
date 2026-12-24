"""Make, fill, read and remove buckets on LOCAL storage emulators only. Dummy credentials; never a real cloud."""
import base64, hashlib, hmac, json, sys, time, urllib.parse, urllib.request
from email.utils import formatdate

# The well-known public development key of the Azurite emulator, published by Microsoft; it is not a secret.
AZURE_KEY = "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw=="

# Send one request to a loopback address and return the status and body.
def send(method, url, body=None, headers=None):
    # Build the request.
    request = urllib.request.Request(url, data=body, method=method, headers=headers or {})
    # Send it and keep the status of refusals too.
    try:
        with urllib.request.urlopen(request, timeout=30) as answer:
            return answer.status, answer.read()
    except urllib.error.HTTPError as error:
        return error.code, error.read()

# Sign and send one Azurite request.
def azure(method, path, query, body=b"", extra=None):
    # Gather the x-ms headers.
    headers = {"x-ms-date": formatdate(usegmt=True), "x-ms-version": "2021-08-06"}
    headers.update(extra or {})
    canonical = "".join(f"{k}:{headers[k]}\n" for k in sorted(headers) if k.startswith("x-ms-"))
    length = str(len(body)) if body else ""
    resource = f"/devstoreaccount1/devstoreaccount1/{path}" + "".join(f"\n{k}:{v}" for k, v in sorted(query.items()))
    text = f"{method}\n\n\n{length}\n\napplication/octet-stream\n\n\n\n\n\n\n{canonical}{resource}"
    signature = base64.b64encode(hmac.new(base64.b64decode(AZURE_KEY), text.encode(), hashlib.sha256).digest()).decode()
    headers.update({"Content-Type": "application/octet-stream", "Authorization": f"SharedKey devstoreaccount1:{signature}"})
    suffix = "?" + urllib.parse.urlencode(query) if query else ""
    return send(method, f"http://127.0.0.1:10000/devstoreaccount1/{path}{suffix}", body if method == "PUT" else None, headers)

# Run one action: platform, action, bucket, optional object name; bytes come from standard input.
def main():
    platform, action, bucket = sys.argv[1:4]
    name = sys.argv[4] if len(sys.argv) > 4 else ""
    data = sys.stdin.buffer.read() if action == "put" else b""
    if platform == "s3":
        url = f"http://127.0.0.1:5001/{bucket}" + (f"/{name}" if name else "")
        method = {"create": "PUT", "put": "PUT", "get": "GET", "delete": "DELETE"}[action]
        # A dummy signature header names the dummy account, so moto does not treat the request as anonymous.
        dummy = "AWS4-HMAC-SHA256 Credential=test/20260101/us-east-1/s3/aws4_request, SignedHeaders=host, Signature=0"
        status, body = send(method, url, data if action == "put" else None, {"Content-Type": "application/octet-stream", "Authorization": dummy, "x-amz-content-sha256": "UNSIGNED-PAYLOAD"})
    elif platform in ("gs", "testbench"):
        base = "http://127.0.0.1:4443" if platform == "gs" else "http://127.0.0.1:9000"
        one = f"{base}/storage/v1/b/{bucket}/o/{urllib.parse.quote(name, safe='')}"
        if action == "create":
            status, body = send("POST", f"{base}/storage/v1/b?project=test", json.dumps({"name": bucket}).encode(), {"Content-Type": "application/json"})
        elif action == "put":
            status, body = send("POST", f"{base}/upload/storage/v1/b/{bucket}/o?uploadType=media&name={urllib.parse.quote(name)}", data, {"Content-Type": "application/octet-stream"})
        elif action == "get":
            status, body = send("GET", one + "?alt=media")
        else:
            status, body = send("DELETE", one if name else f"{base}/storage/v1/b/{bucket}")
    else:
        if action == "create":
            status, body = azure("PUT", bucket, {"restype": "container"})
        elif action == "put":
            status, body = azure("PUT", f"{bucket}/{name}", {}, data, {"x-ms-blob-type": "BlockBlob"})
        elif action == "get":
            status, body = azure("GET", f"{bucket}/{name}", {})
        else:
            status, body = azure("DELETE", f"{bucket}/{name}" if name else bucket, {} if name else {"restype": "container"})
    sys.stdout.buffer.write(body)
    sys.exit(0 if 200 <= status < 300 else 1)

main()
