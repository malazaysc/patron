# Sample CRM

Minimal Django CRM slice for Patron dogfooding.

## Run

```bash
cd fixtures/sample-app
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
python manage.py migrate
python manage.py runserver
```

The SQLite database is configured at `../../.patron/sample-app/db.sqlite3`.
