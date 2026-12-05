from django.urls import path

from . import views


app_name = "crm"

urlpatterns = [
    path("", views.index, name="index"),
    path("contacts/", views.create_contact, name="contact-create"),
    path("contacts/<int:contact_id>/", views.contact_detail, name="contact-detail"),
    path("contacts/<int:contact_id>/notes/", views.create_note, name="note-create"),
    path("contacts/<int:contact_id>/tasks/", views.create_task, name="task-create"),
]
