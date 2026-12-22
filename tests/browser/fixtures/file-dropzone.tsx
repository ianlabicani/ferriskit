import { createRoot } from 'react-dom/client';
import { FileDropzone } from '@/components/file-dropzone';
import '../../../resources/css/app.css';

/** No page of the app takes a file yet, so its tests open this one. */
createRoot(document.getElementById('app') as HTMLElement).render(
    <form>
        <h1>Upload</h1>
        <FileDropzone id="photo" name="photo" accept="image/png" maxBytes={1024} />
        <FileDropzone id="documents" name="documents" multiple />
    </form>,
);
