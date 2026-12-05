from django.contrib import admin

from .models import Contact, ContactNote, ContactTask


admin.site.register(Contact)
admin.site.register(ContactNote)
admin.site.register(ContactTask)
