from django.http import HttpRequest, HttpResponse
from django.shortcuts import get_object_or_404, redirect, render

from .forms import ContactForm, ContactNoteForm, ContactTaskForm
from .models import Contact


def index(request: HttpRequest) -> HttpResponse:
    contacts = list(Contact.objects.prefetch_related("notes", "tasks"))
    selected_contact = contacts[0] if contacts else None
    context = _build_context(selected_contact, ContactForm(), ContactNoteForm(), ContactTaskForm(), contacts)
    return render(request, "crm/index.html", context)


def contact_detail(request: HttpRequest, contact_id: int) -> HttpResponse:
    selected_contact = get_object_or_404(
        Contact.objects.prefetch_related("notes", "tasks"),
        pk=contact_id,
    )
    context = _build_context(
        selected_contact,
        ContactForm(),
        ContactNoteForm(),
        ContactTaskForm(),
    )
    template = "crm/partials/contact_detail.html" if _is_htmx(request) else "crm/index.html"
    return render(request, template, context)


def create_contact(request: HttpRequest) -> HttpResponse:
    if request.method != "POST":
        return redirect("crm:index")

    form = ContactForm(request.POST)
    if form.is_valid():
        selected_contact = form.save()
        note_form = ContactNoteForm()
        task_form = ContactTaskForm()
    else:
        selected_contact = _default_contact()
        note_form = ContactNoteForm()
        task_form = ContactTaskForm()

    context = _build_context(selected_contact, form, note_form, task_form)
    template = "crm/partials/crm_shell.html" if _is_htmx(request) else "crm/index.html"
    return render(request, template, context)


def create_note(request: HttpRequest, contact_id: int) -> HttpResponse:
    contact = get_object_or_404(Contact, pk=contact_id)
    form = ContactNoteForm(request.POST or None)
    if request.method == "POST" and form.is_valid():
        note = form.save(commit=False)
        note.contact = contact
        note.save()
        form = ContactNoteForm()

    context = _build_context(contact, ContactForm(), form, ContactTaskForm())
    template = "crm/partials/contact_detail.html" if _is_htmx(request) else "crm/index.html"
    return render(request, template, context)


def create_task(request: HttpRequest, contact_id: int) -> HttpResponse:
    contact = get_object_or_404(Contact, pk=contact_id)
    form = ContactTaskForm(request.POST or None)
    if request.method == "POST" and form.is_valid():
        task = form.save(commit=False)
        task.contact = contact
        task.save()
        form = ContactTaskForm()

    context = _build_context(contact, ContactForm(), ContactNoteForm(), form)
    template = "crm/partials/contact_detail.html" if _is_htmx(request) else "crm/index.html"
    return render(request, template, context)


def _build_context(selected_contact, contact_form, note_form, task_form, contacts=None):
    contacts = contacts if contacts is not None else list(Contact.objects.prefetch_related("notes", "tasks"))
    return {
        "contacts": contacts,
        "selected_contact": selected_contact,
        "contact_form": contact_form,
        "note_form": note_form,
        "task_form": task_form,
    }


def _default_contact():
    return Contact.objects.order_by("last_name", "first_name", "id").prefetch_related("notes", "tasks").first()


def _is_htmx(request: HttpRequest) -> bool:
    return request.headers.get("HX-Request") == "true"
