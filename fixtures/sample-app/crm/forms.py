from django import forms

from .models import Contact, ContactNote, ContactTask


class ContactForm(forms.ModelForm):
    class Meta:
        model = Contact
        fields = [
            "first_name",
            "last_name",
            "email",
            "company",
            "job_title",
            "phone",
            "status",
        ]


class ContactNoteForm(forms.ModelForm):
    class Meta:
        model = ContactNote
        fields = ["body"]
        widgets = {
            "body": forms.Textarea(attrs={"rows": 4, "placeholder": "Capture what happened."}),
        }


class ContactTaskForm(forms.ModelForm):
    class Meta:
        model = ContactTask
        fields = ["title", "status", "due_date"]
        widgets = {
            "due_date": forms.DateInput(attrs={"type": "date"}),
        }
