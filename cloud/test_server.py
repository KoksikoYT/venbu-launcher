import io
import json
import tempfile
import unittest
from pathlib import Path
from server import app_factory, init, provision, revoke, MAX_BODY

PROFILE={"schema":1,"mc":"1.21.4","loader":"fabric","ram":4,"smart_ram":True,
         "zgc":False,"profile":0,"apply_profile_on_launch":False,"theme":0}

class ApiTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.db=Path(self.temp.name)/"test.sqlite3"
        init(self.db)
        self.a=provision(self.db,"device_a")
        self.b=provision(self.db,"device_b")
        self.app=app_factory(self.db)

    def call(self, method, token, body=None, raw=None):
        data=raw if raw is not None else (json.dumps(body).encode() if body is not None else b"")
        env={"PATH_INFO":"/v1/profiles","REQUEST_METHOD":method,
             "HTTP_AUTHORIZATION": "Bearer "+token,
             "CONTENT_LENGTH":str(len(data)),"CONTENT_TYPE":"application/json","wsgi.input":io.BytesIO(data)}
        status=[]
        response=b"".join(self.app(env,lambda s,h:status.append(int(s.split()[0]))))
        return status[0],json.loads(response)

    def test_isolation(self):
        self.assertEqual(self.call("POST",self.a,PROFILE)[0],201)
        self.assertEqual(self.call("GET",self.b)[0],404)
        self.assertEqual(self.call("GET",self.a),(200,PROFILE))
        self.assertEqual(self.call("GET","unknown_token_012345678901234567890123")[0],401)

    def test_no_secrets_or_invalid_data(self):
        self.assertEqual(self.call("POST",self.a,{**PROFILE,"access_token":"secret"})[0],400)
        self.assertEqual(self.call("POST",self.a,{**PROFILE,"ram":True})[0],400)
        self.assertEqual(self.call("POST",self.a,{**PROFILE,"mc":"../bad"})[0],400)
        self.assertEqual(self.call("POST",self.a,raw=b"x"*(MAX_BODY+1))[0],413)

    def test_history_and_idempotence(self):
        first=self.call("POST",self.a,PROFILE)
        self.assertEqual(first[0],201)
        self.assertEqual(self.call("POST",self.a,PROFILE),(200,{"id":first[1]["id"],"unchanged":True}))
        second={**PROFILE,"ram":8}
        self.assertEqual(self.call("POST",self.a,second)[0],201)
        self.assertEqual(self.call("GET",self.a),(200,second))

    def test_rotation_and_revocation(self):
        self.call("POST",self.a,PROFILE)
        new=provision(self.db,"device_a")
        self.assertEqual(self.call("GET",self.a)[0],401)
        self.assertEqual(self.call("GET",new),(200,PROFILE))
        revoke(self.db,"device_a")
        self.assertEqual(self.call("GET",new)[0],401)

if __name__=="__main__":
    unittest.main()
